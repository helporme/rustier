//! Argument lists, adapter selection, and storage for a synchronous call.

use super::{Decoder, Destination, Encoder, Js, Repr, Result, Source, add};
#[cfg(target_family = "wasm")]
use super::{Owners, encode_value};
use crate::{JsEnv, JsError, JsRef};
#[cfg(not(target_family = "wasm"))]
use rustier_sys::abi::{HandleScope, LocalValue};
use std::{any::TypeId, marker::PhantomData};

pub(super) const INLINE_INPUT: usize = 64;

#[cfg(target_family = "wasm")]
/// An index in the current WebAssembly instance's JavaScript value table.
pub type Slot = u32;
#[cfg(not(target_family = "wasm"))]
/// A local Node-API value valid for the duration of a call.
pub type Slot = rustier_sys::abi::napi_sys::napi_value;

#[cfg(target_family = "wasm")]
type Roots<'a> = &'a mut [Option<JsRef>];
#[cfg(not(target_family = "wasm"))]
type Roots<'a> = &'a HandleScope;

/// Decodes one scalar and advances `bytes` past it on success.
///
/// # Errors
///
/// Returns the decoding error without advancing `bytes` if the input is
/// truncated or invalid for `T`.
#[inline(always)]
pub fn scalar<T: Js>(bytes: &mut &[u8]) -> Result<T> {
    let mut input = Decoder::bytes(bytes);
    let value = T::decode(&mut input)?;
    let Source::Bytes(rest) = input.0 else {
        unreachable!()
    };
    *bytes = rest;
    Ok(value)
}

#[cfg(not(target_family = "wasm"))]
type LocalCall<I> = for<'a> unsafe fn(JsEnv, &'a HandleScope, &[I]) -> Result<Reply<'a>>;

#[cfg(not(target_family = "wasm"))]
/// A generated Node.js call selected for a particular argument and result signature.
pub enum Adapter {
    /// Pass each argument as a local Node-API handle.
    Values(LocalCall<Slot>),
    /// Pass the encoded argument bytes.
    Bytes(LocalCall<u8>),
}

#[cfg(not(target_family = "wasm"))]
/// The result of a Node.js call, valid in the caller's handle scope.
pub enum Reply<'a> {
    /// The call completed without a return value.
    Written,
    /// A JavaScript value to convert directly.
    Value(LocalValue<'a>),
    /// A typed array containing the encoded result.
    Buffer(LocalValue<'a>),
    /// The numeric index of a unit enum variant.
    Index(LocalValue<'a>),
}

#[cfg(not(target_family = "wasm"))]
impl Reply<'_> {
    #[inline]
    fn decode<T: Js>(self) -> Result<T> {
        use super::primitives::FromLocal;
        match self {
            Self::Written => T::decode(&mut Decoder::bytes(&[])),
            Self::Value(value) => T::from_local(value),
            Self::Index(value) => {
                T::decode(&mut Decoder::bytes(&u32::from_local(value)?.to_le_bytes()))
            }
            Self::Buffer(value) => value
                .with_result(|bytes| T::decode(&mut Decoder::bytes(bytes)))
                .ok_or_else(|| JsError::new("expected a result buffer"))?,
        }
    }
}

#[cfg(target_family = "wasm")]
/// A generated WebAssembly call selected for a particular argument and result signature.
pub enum Adapter {
    /// Return the result directly as scalar bits.
    Scalars(unsafe fn(&[u8]) -> Result<u64>),
    /// Pass arguments as indices in the value table.
    Values(unsafe fn(JsEnv, &[Slot]) -> Result<Reply>),
    /// Pass encoded arguments and a destination for the result.
    Bytes(unsafe fn(JsEnv, &[u8], &mut [u8]) -> Result<Reply>),
}

#[cfg(target_family = "wasm")]
/// The result of a call from WebAssembly to JavaScript.
pub enum Reply {
    /// A JavaScript value to convert directly.
    Value(JsRef),
    /// The result fills the supplied destination.
    Written,
    /// The result occupies the first `n` bytes of the destination.
    Prefix(usize),
    /// A JavaScript string to decode as UTF-8.
    Text(JsRef),
    /// A typed array containing the encoded result.
    Buffer(JsRef),
}

#[cfg(target_family = "wasm")]
impl Reply {
    #[inline]
    fn decode<T: Js>(self, output: &[u8]) -> Result<T> {
        match self {
            Self::Written => T::decode(&mut Decoder::bytes(output)),
            Self::Prefix(len) => T::decode(&mut Decoder::bytes(&output[..len])),
            Self::Text(value) => {
                if TypeId::of::<T::Repr>() != TypeId::of::<String>() {
                    unreachable!()
                }
                T::from_utf8_bytes(value.as_ref().string_bytes()?)
            }
            Self::Value(value) => value.to(),
            Self::Buffer(value) => {
                let bytes = value
                    .as_ref()
                    .result_bytes()
                    .ok_or_else(|| JsError::new("expected a result buffer"))?;
                T::decode(&mut Decoder::bytes(&bytes))
            }
        }
    }
}

#[cfg(target_family = "wasm")]
trait FromText: Js {
    fn from_utf8_bytes(bytes: Vec<u8>) -> Result<Self>;
}

#[cfg(target_family = "wasm")]
impl<T: Js> FromText for T {
    default fn from_utf8_bytes(bytes: Vec<u8>) -> Result<Self> {
        // A custom decoder still expects the original length-prefixed wire format.
        let len = u32::try_from(bytes.len()).map_err(|_| JsError::new("record too large"))?;
        let mut wire = Vec::with_capacity(add(4, bytes.len())?);
        wire.extend_from_slice(&len.to_le_bytes());
        wire.extend_from_slice(&bytes);
        T::decode(&mut Decoder::bytes(&wire))
    }
}

#[cfg(target_family = "wasm")]
impl FromText for String {
    fn from_utf8_bytes(bytes: Vec<u8>) -> Result<Self> {
        String::from_utf8(bytes).map_err(|_| JsError::new("invalid UTF-8 string"))
    }
}

/// Describes a recursive type for calls that encode its fields directly.
///
/// # Safety
/// When supported, `Shape` must describe the full binary encoding, including
/// recursive edges, and decoding must not defer user validation past getters.
pub unsafe trait Recursive: Js {
    /// A finite description of the type, including references back to itself.
    type Shape: 'static;
    /// Whether this instantiation can use `Shape` instead of passing handles.
    fn supported() -> bool;
}

unsafe impl<T: Recursive> Recursive for Vec<T> {
    type Shape = Vec<T::Shape>;
    fn supported() -> bool {
        T::supported()
    }
}

unsafe impl<T: Recursive> Recursive for Option<T> {
    type Shape = Option<T::Shape>;
    fn supported() -> bool {
        T::supported()
    }
}

unsafe impl<T: Recursive> Recursive for Box<T> {
    type Shape = T::Shape;
    fn supported() -> bool {
        T::supported()
    }
}

pub struct Probe<T>(PhantomData<fn() -> T>);

/// Converts a fieldless enum between its JavaScript name and a numeric index.
///
/// # Safety
/// `Names` must be the four-byte unit enum representation with the exact
/// variant order used by `index` and `from_index`.
pub unsafe trait UnitEnum: Js<Repr = String> {
    /// The representation listing the JavaScript names in declaration order.
    type Names: Repr;
    /// Returns the zero-based position of this variant.
    fn index(&self) -> u32;
    /// Returns the variant at `index`, or an error if it does not exist.
    fn from_index(index: u32) -> Result<Self>;
}

pub struct Discriminant<T>(T);

type OutputProbe<T, R> = (Probe<T>, fn(T) -> R);

// The private wire type is used only for a top-level js! slot. If a
// specialization isn't available, use the public string representation.
unsafe impl<T: UnitEnum> Js for Discriminant<T> {
    type Repr = T::Names;

    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            self.0.index().encode(out)
        } else {
            self.0.encode(out)
        }
    }

    fn decode(input: &mut Decoder) -> Result<Self> {
        match input.0 {
            Source::Bytes(_) => T::from_index(u32::decode(input)?).map(Self),
            Source::Value(_) => T::decode(input).map(Self),
        }
    }
}

impl<T: UnitEnum> Probe<T> {
    pub fn argument(self, value: T) -> Discriminant<T> {
        Discriminant(value)
    }

    pub fn result(self) -> OutputProbe<Discriminant<T>, T> {
        (Probe::output(), |value| value.0)
    }
}

pub struct Shape<T, R>(PhantomData<fn() -> (T, R)>, bool);

impl<T, R> Shape<T, R> {
    pub fn pair<U, S>(self, rest: Shape<U, S>) -> Shape<(T, U), (R, S)> {
        Shape(PhantomData, self.1 && rest.1)
    }
}

impl<T> Probe<T> {
    pub fn of(_: &T) -> Self {
        Self(PhantomData)
    }

    pub fn output() -> Self {
        Self(PhantomData)
    }
}

impl<T: Recursive> Probe<T> {
    pub fn shape(self) -> Shape<T, T::Shape> {
        Shape(PhantomData, T::supported())
    }
}

pub trait DefaultShape<T: Argument> {
    fn shape(self) -> Shape<T, T::Repr>;
    fn argument(self, value: T) -> T;
    fn result(self) -> OutputProbe<T, T>;
}

impl<T: Argument> DefaultShape<T> for Probe<T> {
    fn argument(self, value: T) -> T {
        value
    }

    fn result(self) -> OutputProbe<T, T> {
        (self, std::convert::identity)
    }

    fn shape(self) -> Shape<T, T::Repr> {
        Shape(PhantomData, true)
    }
}

pub trait Arguments {
    type Signature: Repr;
    fn size(&self) -> Result<usize>;
    fn encode(self, out: &mut Encoder) -> Result<()>;
    fn values(self, env: JsEnv, slots: &mut [Slot], roots: Roots<'_>) -> Result<()>;
}

impl Arguments for () {
    type Signature = ();
    fn size(&self) -> Result<usize> {
        Ok(0)
    }
    fn encode(self, _: &mut Encoder) -> Result<()> {
        Ok(())
    }
    fn values(self, _: JsEnv, _: &mut [Slot], _: Roots<'_>) -> Result<()> {
        Ok(())
    }
}

impl<A: Argument, Rest: Arguments> Arguments for (A, Rest) {
    type Signature = (A::Repr, Rest::Signature);

    fn size(&self) -> Result<usize> {
        add(self.0.size()?, self.1.size()?)
    }

    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        self.0.write(out)?;
        self.1.encode(out)
    }

    #[inline]
    fn values(self, env: JsEnv, slots: &mut [Slot], roots: Roots<'_>) -> Result<()> {
        let (slot, slots) = slots.split_first_mut().unwrap();
        #[cfg(target_family = "wasm")]
        let roots = {
            let (owner, remaining) = roots.split_first_mut().unwrap();
            let value = encode_value(env, |out| self.0.write(out))?;
            *slot = owner.insert(value).as_ref().as_raw();
            remaining
        };
        #[cfg(not(target_family = "wasm"))]
        {
            let mut out = Encoder {
                env,
                destination: Destination::Local(roots, slot),
            };
            self.0.write(&mut out)?;
            // A composite argument needs a JsRef only while its fields are
            // being defined. The local handle then roots it through the call.
            if let Destination::Value(Some(value)) = out.destination {
                *slot = roots.value(value.as_ref())?;
            }
        }
        self.1.values(env, slots, roots)
    }
}

pub trait Argument {
    type Repr: Repr;
    fn size(&self) -> Result<usize>;
    fn write(self, out: &mut Encoder) -> Result<()>;
}

// Internal synchronous calls can borrow a live handle. The reference stays
// captured by the call until the adapter has consumed the slot.
pub(crate) struct Borrowed<'a>(pub &'a JsRef);

impl Argument for Borrowed<'_> {
    type Repr = JsRef;

    fn size(&self) -> Result<usize> {
        self.0.byte_size()
    }

    #[inline]
    fn write(self, out: &mut Encoder) -> Result<()> {
        match &mut out.destination {
            #[cfg(target_family = "wasm")]
            Destination::Bytes { .. } => out.write(&self.0.as_ref().as_raw().to_le_bytes()),
            #[cfg(not(target_family = "wasm"))]
            Destination::Local(scope, slot) => {
                **slot = scope.value(self.0.as_ref())?;
                Ok(())
            }
            _ => out.write_js_value(self.0.clone()),
        }
    }
}

impl Argument for crate::JsValue<'_> {
    type Repr = JsRef;

    fn size(&self) -> Result<usize> {
        Ok(JsRef::BYTE_SIZE.unwrap())
    }

    #[inline]
    fn write(self, out: &mut Encoder) -> Result<()> {
        if self.env() != out.env {
            return Err(JsError::new("JsValue belongs to another environment"));
        }
        match &mut out.destination {
            #[cfg(target_family = "wasm")]
            Destination::Bytes { .. } => out.write(&self.as_raw().to_le_bytes()),
            #[cfg(not(target_family = "wasm"))]
            Destination::Local(_, slot) => {
                **slot = self.as_raw();
                Ok(())
            }
            _ => out.write_js_value(self.retain()),
        }
    }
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
pub unsafe fn invoke<const N: usize, A: Arguments, T: Js, S: 'static, R: 'static>(
    env: JsEnv,
    inputs: Shape<A, S>,
    result: Shape<T, R>,
    args: A,
    select: unsafe extern "Rust" fn(TypeId) -> Adapter,
) -> Result<T> {
    let signature = if inputs.1 && result.1 {
        TypeId::of::<(S, R)>()
    } else {
        TypeId::of::<()>()
    };
    match unsafe { select(signature) } {
        #[cfg(not(target_family = "wasm"))]
        Adapter::Values(call) => HandleScope::with(env.into(), |scope| {
            let mut slots = [Slot::default(); N];
            args.values(env, &mut slots, scope)?;
            unsafe { call(env, scope, &slots) }?.decode()
        }),
        #[cfg(target_family = "wasm")]
        Adapter::Values(call) => {
            let mut slots = [Slot::default(); N];
            let mut owners = [const { None }; N];
            args.values(env, &mut slots, &mut owners)?;
            let reply = unsafe { call(env, &slots) }?;
            drop(owners);
            reply.decode(&[])
        }
        #[cfg(target_family = "wasm")]
        Adapter::Scalars(call) => storage(A::Signature::BYTE_SIZE.unwrap(), |input| {
            with_input(env, args, input, None, |input| {
                let raw = unsafe { call(input) }?.to_le_bytes();
                T::decode(&mut Decoder::bytes(&raw[..T::Repr::BYTE_SIZE.unwrap()]))
            })
        }),
        Adapter::Bytes(call) => {
            let recursive = || TypeId::of::<S>() != TypeId::of::<A::Signature>();
            let fixed = || {
                if recursive() {
                    Some(INLINE_INPUT)
                } else {
                    A::Signature::BYTE_SIZE
                }
            };
            let size = fixed().map_or_else(|| args.size(), Ok)?;
            #[cfg(not(target_family = "wasm"))]
            let output = 0;
            #[cfg(target_family = "wasm")]
            let output = if TypeId::of::<R>() != TypeId::of::<T::Repr>() {
                64
            } else if recursive() || TypeId::of::<T::Repr>() == TypeId::of::<JsRef>() {
                0
            } else if TypeId::of::<T::Repr>() == TypeId::of::<String>() {
                64
            } else {
                T::Repr::BYTE_SIZE.unwrap_or(64)
            };
            storage(add(size, output)?, |bytes| {
                let (input, _output) = bytes.split_at_mut(fixed().unwrap_or(size));
                with_input(env, args, input, recursive().then(Vec::new), |input| {
                    #[cfg(target_family = "wasm")]
                    return unsafe { call(env, input, _output) }?.decode(_output);
                    #[cfg(not(target_family = "wasm"))]
                    HandleScope::with(env.into(), |scope| {
                        unsafe { call(env, scope, input) }?.decode()
                    })
                })
            })
        }
    }
}

#[inline(always)]
fn with_input<T>(
    env: JsEnv,
    args: impl Arguments,
    input: &mut [u8],
    mut overflow: Option<Vec<u8>>,
    run: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    // Keep descriptor owners in this frame, including across reentrant calls.
    let mut out = Encoder {
        env,
        destination: Destination::Bytes {
            rest: input,
            overflow: overflow.as_mut(),
            #[cfg(target_family = "wasm")]
            owners: &mut Owners::default(),
        },
    };
    args.encode(&mut out)?;
    let Destination::Bytes { rest, .. } = out.destination else {
        unreachable!()
    };
    let remaining = rest.len();
    let bytes = match overflow.as_mut() {
        Some(heap) if !heap.is_empty() => {
            heap[..input.len()].copy_from_slice(input);
            &heap[..]
        }
        Some(_) => &input[..input.len() - remaining],
        None if remaining == 0 => input,
        None => return Err(JsError::new("encoded value shorter than its declared size")),
    };
    run(bytes)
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
