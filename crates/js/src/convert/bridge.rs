//! Argument lists, adapter selection, and storage for a synchronous call.

use super::{Decoder, Destination, Encoder, Js, Repr, Result, add};
#[cfg(target_family = "wasm")]
use super::{Owners, encode_value};
use crate::{JsEnv, JsError, JsValue};
#[cfg(not(target_family = "wasm"))]
use rustier_sys::abi::HandleScope;
use std::any::TypeId;

#[cfg(target_family = "wasm")]
pub type Slot = u32;
#[cfg(not(target_family = "wasm"))]
pub type Slot = rustier_sys::abi::napi_sys::napi_value;

#[inline]
pub fn scalar<T: Js>(bytes: &mut &[u8]) -> Result<T> {
    let mut input = Decoder::Bytes(bytes);
    let value = T::decode(&mut input)?;
    let Decoder::Bytes(rest) = input else {
        unreachable!()
    };
    *bytes = rest;
    Ok(value)
}

/// A specialized adapter accepts the whole signature at once. Unresolved
/// instantiations use local values, never a guessed layout or runtime schema.
pub enum Adapter {
    Values(unsafe fn(JsEnv, &[Slot]) -> Result<Reply>),
    Bytes(unsafe fn(JsEnv, &[u8], &mut [u8]) -> Result<Reply>),
}

pub enum Reply {
    Value(JsValue),
    Written,
    Buffer(JsValue),
}

impl Reply {
    fn decode<T: Js>(self, output: &[u8]) -> Result<T> {
        match self {
            Self::Written => T::decode(&mut Decoder::Bytes(output)),
            Self::Value(value) => value.to(),
            Self::Buffer(value) => {
                let bytes = value
                    .as_ref()
                    .result_bytes()
                    .ok_or_else(|| JsError::new("expected a result buffer"))?;
                T::decode(&mut Decoder::Bytes(&bytes))
            }
        }
    }
}

pub trait Arguments {
    type Signature: 'static;
    const SIZE: Option<usize>;
    fn size(&self) -> Result<usize>;
    fn encode(self, out: &mut Encoder) -> Result<()>;
    fn values(
        self,
        env: JsEnv,
        slots: &mut [Slot],
        #[cfg(target_family = "wasm")] owners: &mut [Option<JsValue>],
        #[cfg(not(target_family = "wasm"))] scope: &HandleScope,
    ) -> Result<()>;
}

impl Arguments for () {
    type Signature = ();
    const SIZE: Option<usize> = Some(0);
    fn size(&self) -> Result<usize> {
        Ok(0)
    }
    fn encode(self, _: &mut Encoder) -> Result<()> {
        Ok(())
    }
    fn values(
        self,
        _: JsEnv,
        _: &mut [Slot],
        #[cfg(target_family = "wasm")] _: &mut [Option<JsValue>],
        #[cfg(not(target_family = "wasm"))] _: &HandleScope,
    ) -> Result<()> {
        Ok(())
    }
}

impl<A: Argument, Rest: Arguments> Arguments for (A, Rest) {
    type Signature = (A::Repr, Rest::Signature);
    const SIZE: Option<usize> = match (A::Repr::BYTE_SIZE, Rest::SIZE) {
        (Some(a), Some(b)) => a.checked_add(b),
        _ => None,
    };

    fn size(&self) -> Result<usize> {
        add(self.0.size()?, self.1.size()?)
    }

    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        self.0.write(out)?;
        self.1.encode(out)
    }

    #[inline]
    fn values(
        self,
        env: JsEnv,
        slots: &mut [Slot],
        #[cfg(target_family = "wasm")] owners: &mut [Option<JsValue>],
        #[cfg(not(target_family = "wasm"))] scope: &HandleScope,
    ) -> Result<()> {
        let (slot, slots) = slots.split_first_mut().unwrap();
        #[cfg(target_family = "wasm")]
        {
            let (owner, owners) = owners.split_first_mut().unwrap();
            let value = encode_value(env, |out| self.0.write(out))?;
            *slot = owner.insert(value).as_ref().as_raw();
            self.1.values(env, slots, owners)
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let mut out = Encoder {
                env,
                destination: Destination::Local(scope, slot),
            };
            self.0.write(&mut out)?;
            // A composite argument needs a JsValue only while its fields are
            // being defined. The local handle then roots it through the call.
            if let Destination::Value(Some(value)) = out.destination {
                *slot = scope.value(value.as_ref())?;
            }
            self.1.values(env, slots, scope)
        }
    }
}

pub trait Argument {
    type Repr: Repr;
    fn size(&self) -> Result<usize>;
    fn write(self, out: &mut Encoder) -> Result<()>;
}

impl<T: Js> Argument for T {
    type Repr = T::Repr;
    fn size(&self) -> Result<usize> {
        self.byte_size()
    }
    #[inline]
    fn write(self, out: &mut Encoder) -> Result<()> {
        self.encode(out)
    }
}

impl Argument for &str {
    type Repr = String;
    fn size(&self) -> Result<usize> {
        String::BYTE_SIZE.map_or_else(|| add(4, self.len()), Ok)
    }
    fn write(self, out: &mut Encoder) -> Result<()> {
        // The call captures this borrow, so it outlives the synchronous read.
        out.string(self)
    }
}

/// # Safety
/// The selector must be the bridge generated for this body and arity.
#[inline]
pub unsafe fn invoke<const N: usize, A: Arguments, T: Js>(
    env: JsEnv,
    args: A,
    select: unsafe extern "Rust" fn(TypeId) -> Adapter,
) -> Result<T> {
    let signature = TypeId::of::<(A::Signature, T::Repr)>();
    match unsafe { select(signature) } {
        Adapter::Values(call) => {
            let mut slots = [Slot::default(); N];
            #[cfg(target_family = "wasm")]
            let value = {
                let mut owners = [const { None }; N];
                args.values(env, &mut slots, &mut owners)?;
                unsafe { call(env, &slots) }?
            };
            #[cfg(not(target_family = "wasm"))]
            let value = HandleScope::with(env.into(), |scope| {
                args.values(env, &mut slots, scope)?;
                unsafe { call(env, &slots) }
            })?;
            value.decode(&[])
        }
        Adapter::Bytes(call) => {
            let size = A::SIZE.map_or_else(|| args.size(), Ok)?;
            let output = if TypeId::of::<T::Repr>() == TypeId::of::<JsValue>() {
                0
            } else {
                T::Repr::BYTE_SIZE.unwrap_or(0)
            };
            storage(add(size, output)?, |bytes| {
                let (input, output) = bytes.split_at_mut(size);
                // Keep descriptor owners in this frame, including across reentrant calls.
                #[cfg(target_family = "wasm")]
                let mut owners = Owners::default();
                let mut out = Encoder {
                    env,
                    destination: Destination::Bytes {
                        rest: input,
                        #[cfg(target_family = "wasm")]
                        owners: &mut owners,
                    },
                };
                args.encode(&mut out)?;
                if matches!(out.destination, Destination::Bytes { ref rest, .. } if !rest.is_empty())
                {
                    return Err(JsError::new("encoded value shorter than its declared size"));
                }
                unsafe { call(env, input, output) }?.decode(output)
            })
        }
    }
}

#[inline]
fn storage<T>(size: usize, run: impl FnOnce(&mut [u8]) -> Result<T>) -> Result<T> {
    macro_rules! fixed {
        ($($capacity:literal),+) => {
            $(if size <= $capacity {
                return run(&mut [0; $capacity][..size]);
            })+
        };
    }
    fixed!(0, 4, 8, 12, 16, 32, 64, 128, 256);
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(size)
        .map_err(|_| JsError::new("value too large"))?;
    bytes.resize(size, 0);
    run(&mut bytes)
}
