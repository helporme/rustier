//! Conversions between Rust values and their JavaScript representations.
//!
//! See [`Js`] for the built-in conversions and [`Encoder`] for an example
//! of implementing a custom conversion.

pub use crate::repr::{Map, Repr, Set};
use crate::{JsEnv, JsError, JsRef, JsValue, JsValueType, js};
#[cfg(target_family = "wasm")]
use rustier_sys::buffer::Storage;

pub(crate) mod bridge;
mod collections;
mod primitives;

type Result<T> = std::result::Result<T, JsError>;

/// A Rust type that can be converted to and from JavaScript.
///
/// Prefer [`#[derive(Js)]`](derive@rustier_js_proc::Js) over a manual
/// implementation whenever possible.
///
/// Use [`JsRef::from`] to convert a Rust value and [`JsRef::to`] to
/// read it back. The `rs` template uses these conversions for owned inputs
/// and results, as does [`js!`] for arguments and explicitly typed results.
/// Use [`into_handle`](crate::handle::IntoHandle::into_handle) to keep a
/// value in Rust instead.
///
/// # Built-in conversions
///
/// | Rust | JavaScript |
/// | --- | --- |
/// | `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `f32`, `f64` | Number |
/// | `i64`, `u64`, `i128`, `u128`, `isize`, `usize` | BigInt |
/// | `bool` | Boolean |
/// | `String`, `char` | String |
/// | `()` | `undefined` |
/// | `Option<T>` | The value of `Some`, or `undefined` for `None` |
/// | `Box<T>` | The representation of `T` |
/// | `Vec<T>`, `[T; N]`, tuples of 1 to 12 elements | Array |
/// | `HashSet`, `BTreeSet` | Set |
/// | `HashMap`, `BTreeMap` | Object for `String` or `char` keys, Map otherwise |
/// | [`JsRef`] | The original JavaScript value |
/// | [`JsBuffer<T>`](crate::JsBuffer) | A shared typed array |
/// | [`Rs<T>`](crate::Rs) | An opaque handle to the Rust value |
///
/// When converting **from JavaScript**:
///
/// * Integers must be in range and have no fractional part. Numbers and
///   bigints are not interchangeable. `f32` rounds to the nearest value
///   but rejects finite numbers that would round to infinity.
/// * A `char` requires a string containing one Unicode scalar value.
/// * Both `null` and `undefined` convert to `()` or `None`.
/// * Rust arrays and tuples require a JavaScript array of the exact
///   length. A `Vec` accepts any array length. To copy numbers from a
///   typed array, use [`read_array`](crate::utils::array::read_array).
///
/// # Implementing `Js` manually
///
/// Delegate to an existing implementation as shown below, or use
/// [`Encoder`] and [`Decoder`] to process individual fields.
///
/// # Safety
///
/// [`encode`](Self::encode) and [`decode`](Self::decode) must follow
/// [`Repr`](Self::Repr) exactly, including field order. The size returned
/// by [`byte_size`](Self::byte_size) must match the encoded input.
/// Use only the encoder's operations to produce handles or references
/// to memory. If overriding [`Layout`](Self::Layout), uphold the
/// [layout requirements](Layout).
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{Decoder, Encoder, Js, JsError};
///
/// struct Count(u32);
///
/// // SAFETY: Both directions delegate to the declared u32 representation.
/// unsafe impl Js for Count {
///     type Repr = u32;
///
///     fn encode(self, out: &mut Encoder) -> Result<(), JsError> {
///         self.0.encode(out)
///     }
///
///     fn decode(input: &mut Decoder) -> Result<Self, JsError> {
///         u32::decode(input).map(Count)
///     }
/// }
///
/// assert_eq!(Count(7).byte_size().unwrap(), 4);
/// ```
pub unsafe trait Js: Sized {
    /// The [representation](Repr) used to encode and decode this type.
    type Repr: Repr;

    /// Whether collections can copy elements directly. Keep the default
    /// [`Opaque`] to run the conversion methods for every element.
    type Layout: Layout<Self> = Opaque;

    /// Returns the number of bytes needed to encode this input.
    ///
    /// Override this method when [`Repr::BYTE_SIZE`] is `None`. If another
    /// type handles the encoding, its `byte_size` can provide the size.
    ///
    /// # Errors
    ///
    /// Returns an error if the size overflows or the default implementation
    /// is used with a variable-size representation.
    fn byte_size(&self) -> Result<usize> {
        Self::Repr::BYTE_SIZE.ok_or_else(|| JsError::new("missing variable input size"))
    }

    /// Writes one value to `out`, consuming `self`.
    ///
    /// # Errors
    ///
    /// Returns an error if the encoder cannot write the value or any of
    /// its fields.
    fn encode(self, out: &mut Encoder) -> Result<()>;

    /// Reads one value from `input`.
    ///
    /// # Errors
    ///
    /// Returns an error if the input cannot be read or does not represent
    /// a valid value of this type.
    fn decode(input: &mut Decoder) -> Result<Self>;
}

/// Specifies whether a collection of `T` can be converted by copying bytes.
///
/// The default [`Js::Layout`] is [`Opaque`]. Use it for types that need
/// validation or other work during conversion.
///
/// # Safety
///
/// If `COMPATIBLE` is true, `T` must be nonempty and padding-free, and its
/// bytes must match its complete binary representation in both directions.
/// Every bit pattern must be valid without validation or drop glue.
pub unsafe trait Layout<T: Js> {
    /// Whether a byte copy can replace encoding and decoding each element.
    const COMPATIBLE: bool;
}

/// The default [`Layout`], which converts each element individually.
pub struct Opaque;

unsafe impl<T: Js> Layout<T> for Opaque {
    const COMPATIBLE: bool = false;
}

/// Encodes a Rust value for use in JavaScript.
///
/// An implementation of [`Js::encode`] receives an `Encoder`. It can
/// delegate to another type's implementation or write the fields of an
/// object or array in the order specified by [`Js::Repr`].
///
/// # Examples
///
/// Encoding a point as an object with two properties:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{Decoder, Encoder, Js, JsError};
/// use rustier::repr::{Field, Object};
///
/// struct Point {
///     x: f64,
///     y: f64,
/// }
///
/// // SAFETY: Both methods use the declared field types and order.
/// unsafe impl Js for Point {
///     type Repr = Object<(Field<"x", f64>, Field<"y", f64>)>;
///
///     fn encode(self, out: &mut Encoder) -> Result<(), JsError> {
///         out.object()?;
///         out.field("x", self.x)?;
///         out.field("y", self.y)
///     }
///
///     fn decode(input: &mut Decoder) -> Result<Self, JsError> {
///         input.object()?;
///         Ok(Point {
///             x: input.field("x")?,
///             y: input.field("y")?,
///         })
///     }
/// }
/// ```
pub struct Encoder<'a> {
    pub(crate) env: JsEnv,
    destination: Destination<'a>,
}

#[cfg(target_family = "wasm")]
#[derive(Default)]
struct Owners {
    allocations: smallvec::SmallVec<[Storage; 4]>,
    values: smallvec::SmallVec<[JsRef; 4]>,
}

enum Destination<'a> {
    Bytes {
        rest: &'a mut [u8],
        overflow: Option<&'a mut Vec<u8>>,
        #[cfg(target_family = "wasm")]
        owners: &'a mut Owners,
    },
    Value(Option<JsRef>),
    #[cfg(not(target_family = "wasm"))]
    Local(&'a rustier_sys::abi::HandleScope, &'a mut bridge::Slot),
}

impl Encoder<'_> {
    /// Writes a static string, such as a string literal, as a JavaScript string.
    ///
    /// For an owned `String`, use [`Js::encode`] instead.
    ///
    /// # Errors
    ///
    /// Returns an error if the string is too long or does not fit in the
    /// space reserved for it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{Encoder, JsError};
    /// # fn encode(out: &mut Encoder) -> Result<(), JsError> {
    /// out.write_str("Hello, world!")?;
    /// # Ok(()) }
    /// ```
    pub fn write_str(&mut self, value: &'static str) -> Result<()> {
        self.string(value)
    }

    fn string(&mut self, value: &str) -> Result<()> {
        match &mut self.destination {
            Destination::Bytes { .. } => {
                #[cfg(target_family = "wasm")]
                self.write(&value.as_ptr().expose_provenance().to_le_bytes())?;
                self.length(value.len())?;
                #[cfg(not(target_family = "wasm"))]
                self.write(value.as_bytes())?;
            }
            Destination::Value(slot) => {
                *slot = Some(rustier_sys::JsValue::string(self.env.into(), value).into());
            }
            #[cfg(not(target_family = "wasm"))]
            Destination::Local(scope, slot) => **slot = scope.string(value),
        }
        Ok(())
    }

    #[cfg(target_family = "wasm")]
    fn write_allocation<T: crate::JsBufferElement>(
        &mut self,
        allocation: crate::Allocation<T>,
    ) -> Result<()> {
        self.write(&allocation.as_ptr().expose_provenance().to_le_bytes())?;
        self.length(allocation.len())?;
        let Destination::Bytes { owners, .. } = &mut self.destination else {
            unreachable!()
        };
        if allocation.capacity() != 0 {
            owners
                .allocations
                .push(Storage::from_vec(allocation.into_vec()));
        }
        Ok(())
    }

    /// Consumes the handle and writes the JavaScript value it refers to.
    ///
    /// If `value` refers to an object, JavaScript receives the same object,
    /// not a copy. Pass `value.clone()` to keep a handle in Rust.
    ///
    /// # Errors
    ///
    /// Returns an error if `value` belongs to a different JavaScript
    /// environment or the reference cannot be written.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{Encoder, JsError, JsRef};
    /// # fn encode(out: &mut Encoder, callback: JsRef) -> Result<(), JsError> {
    /// out.write_js_value(callback)?;
    /// # Ok(()) }
    /// ```
    #[inline]
    pub fn write_js_value(&mut self, value: JsRef) -> Result<()> {
        match &mut self.destination {
            #[cfg(target_family = "wasm")]
            Destination::Bytes { owners, .. } => {
                let slot = value.as_ref().as_raw();
                owners.values.push(value);
                self.write(&slot.to_le_bytes())
            }
            #[cfg(not(target_family = "wasm"))]
            Destination::Local(scope, slot) => {
                **slot = scope.value(value.as_ref())?;
                Ok(())
            }
            _ => self.value(value),
        }
    }

    /// Begins an object.
    ///
    /// Call [`field`](Self::field) once for each property, in the order
    /// given by the object's representation. See [`Encoder`] for a
    /// complete example.
    ///
    /// # Errors
    ///
    /// Returns an error if the object cannot be created.
    pub fn object(&mut self) -> Result<()> {
        if !self.is_binary() {
            self.value(rustier_sys::JsValue::object(self.env.into()).into())?;
        }
        Ok(())
    }

    /// Begins an array.
    ///
    /// Write the elements in order with [`field`](Self::field), using
    /// their indices as names.
    ///
    /// # Errors
    ///
    /// Returns an error if the array cannot be created.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{Encoder, JsError};
    /// # fn encode(out: &mut Encoder) -> Result<(), JsError> {
    /// out.array()?;
    /// out.field("0", 3i32)?;
    /// out.field("1", 4i32)?;
    /// # Ok(()) }
    /// ```
    pub fn array(&mut self) -> Result<()> {
        if !self.is_binary() {
            self.value(js!(return []).at(self.env)?)?;
        }
        Ok(())
    }

    /// Consumes `value` and writes it as an own property named `name`.
    ///
    /// Call [`object`](Self::object) or [`array`](Self::array) before
    /// writing the first field. The name and type of each field must
    /// match the corresponding field in [`Js::Repr`].
    ///
    /// # Errors
    ///
    /// Returns an error if `value` cannot be encoded or the property
    /// cannot be defined.
    pub fn field<T: Js>(&mut self, name: &str, value: T) -> Result<()> {
        if self.is_binary() {
            return value.encode(self);
        }
        self.put(name, materialize(self.env, value)?)
    }

    /// Writes a [tagged enum](crate::repr::Tagged) variant.
    ///
    /// `key` names the tag property and `name` is its string value.
    /// `index` is the zero-based position in the variant list. Use `u8`
    /// for up to 255 variants, `u16` for up to 65535, and `u32` otherwise.
    /// Use the same integer type with [`Decoder::variant`].
    ///
    /// Start `write` with [`object`](Self::object), then write the named
    /// fields or use [`payload`](Self::payload) for a tuple variant.
    ///
    /// # Errors
    ///
    /// Returns an error if writing the tag or fields fails.
    ///
    /// # Examples
    ///
    /// Writing the second variant of a two-variant enum as
    /// `{ kind: "Point", values: [3, 4] }`:
    ///
    /// ```
    /// # use rustier_js::{Encoder, JsError};
    /// # fn encode(out: &mut Encoder) -> Result<(), JsError> {
    /// out.variant(1_u8, "kind", "Point", |out| {
    ///     out.object()?;
    ///     out.payload(|out| {
    ///         out.array()?;
    ///         out.field("0", 3_i32)?;
    ///         out.field("1", 4_i32)
    ///     })
    /// })?;
    /// # Ok(()) }
    /// ```
    pub fn variant(
        &mut self,
        index: impl Js,
        key: &str,
        name: &str,
        write: impl FnOnce(&mut Encoder) -> Result<()>,
    ) -> Result<()> {
        if self.is_binary() {
            index.encode(self)?;
            return write(self);
        }
        write(self)?;
        self.put(
            key,
            rustier_sys::JsValue::string(self.env.into(), name).into(),
        )
    }

    /// Writes the `values` array of a tuple variant.
    ///
    /// Call this inside [`variant`](Self::variant) after starting the
    /// object. Start `write` with [`array`](Self::array).
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails or the property cannot be defined.
    pub fn payload(&mut self, write: impl FnOnce(&mut Encoder) -> Result<()>) -> Result<()> {
        if self.is_binary() {
            return write(self);
        }
        self.put("values", encode_value(self.env, write)?)
    }

    pub(crate) fn value(&mut self, value: JsRef) -> Result<()> {
        if value.env() != self.env {
            return Err(JsError::new("JsRef belongs to another environment"));
        }
        if self.is_binary() {
            return Err(JsError::new("expected a binary input"));
        }
        self.destination = Destination::Value(Some(value));
        Ok(())
    }

    #[inline]
    fn is_binary(&self) -> bool {
        matches!(self.destination, Destination::Bytes { .. })
    }

    #[inline]
    fn write(&mut self, data: &[u8]) -> Result<()> {
        let Destination::Bytes { rest, overflow, .. } = &mut self.destination else {
            unreachable!()
        };
        let Some(dst) = rest.split_off_mut(..data.len()) else {
            return Self::spill(rest, overflow.as_deref_mut(), data);
        };
        dst.copy_from_slice(data);
        Ok(())
    }

    #[inline(never)]
    fn spill(rest: &mut &mut [u8], overflow: Option<&mut Vec<u8>>, data: &[u8]) -> Result<()> {
        let bytes =
            overflow.ok_or_else(|| JsError::new("encoded value exceeds its declared size"))?;
        let (head, tail) = data.split_at(rest.len());
        std::mem::take(rest).copy_from_slice(head);
        // The inline prefix is still borrowed by the encoder. Fill it in once
        // the complete argument list has been written.
        if bytes.is_empty() {
            bytes
                .try_reserve(bridge::INLINE_INPUT)
                .map_err(|_| JsError::new("value too large"))?;
            bytes.resize(bridge::INLINE_INPUT, 0);
        }
        bytes
            .try_reserve(tail.len())
            .map_err(|_| JsError::new("value too large"))?;
        bytes.extend_from_slice(tail);
        Ok(())
    }

    fn length(&mut self, len: usize) -> Result<()> {
        let len = u32::try_from(len).map_err(|_| JsError::new("value too long"))?;
        self.write(&len.to_le_bytes())
    }

    fn container(&self) -> Result<&JsRef> {
        match &self.destination {
            Destination::Value(Some(value)) => Ok(value),
            _ => Err(JsError::new("missing object")),
        }
    }

    fn put(&self, key: impl bridge::Argument, value: JsRef) -> Result<()> {
        let object = self.container()?;
        js!(Object.defineProperty(@{object}, @{key}, {
            __proto__: null, value: @{value}, writable: true, enumerable: true, configurable: true
        }))
        .at(self.env)
    }
}

fn encode_value(env: JsEnv, write: impl FnOnce(&mut Encoder) -> Result<()>) -> Result<JsRef> {
    let mut out = Encoder {
        env,
        destination: Destination::Value(None),
    };
    write(&mut out)?;
    match out.destination {
        Destination::Value(Some(value)) => Ok(value),
        _ => Err(JsError::new("encoder did not write a value")),
    }
}

fn materialize<T: Js>(env: JsEnv, value: T) -> Result<JsRef> {
    encode_value(env, |out| value.encode(out))
}

/// Reads a Rust value from JavaScript.
///
/// An implementation of [`Js::decode`] receives a `Decoder`. Read fields
/// in the same order in which [`Js::encode`] writes them.
///
/// See [`Encoder`] for an example that implements both methods.
pub struct Decoder<'a>(Source<'a>);

enum Source<'a> {
    Bytes(&'a [u8]),
    Value(JsValue<'a>),
}

trait FieldRepr {
    fn optional() -> bool;
}

impl<T> FieldRepr for T {
    default fn optional() -> bool {
        false
    }
}

impl<T> FieldRepr for Option<T> {
    fn optional() -> bool {
        true
    }
}

impl<'a> Decoder<'a> {
    fn bytes(bytes: &'a [u8]) -> Self {
        Self(Source::Bytes(bytes))
    }

    pub(crate) fn value(value: JsValue<'a>) -> Self {
        Self(Source::Value(value))
    }

    /// Checks that the value is an object before reading its fields.
    ///
    /// This accepts arrays but not `null` or functions. It does not check
    /// for specific properties; use [`field`](Self::field) for that.
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not an object.
    pub fn object(&self) -> Result<()> {
        if let Source::Value(value) = &self.0
            && value.type_of() != JsValueType::Object
        {
            return Err(JsError::new("expected an object"));
        }
        Ok(())
    }

    /// Reads the own property named `key` as a value of type `T`.
    ///
    /// Inherited properties are ignored. If `T` is an [`Option`], a
    /// missing property is read as [`None`].
    ///
    /// # Errors
    ///
    /// Returns an error if a required property is missing, its getter
    /// throws an exception, or its value cannot be converted to `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{Decoder, JsError};
    /// # fn decode(input: &mut Decoder) -> Result<(), JsError> {
    /// input.object()?;
    /// let width: u32 = input.field("width")?;
    /// let height: Option<u32> = input.field("height")?;
    /// # Ok(()) }
    /// ```
    pub fn field<T: Js>(&mut self, key: &str) -> Result<T> {
        let Source::Value(object) = self.0 else {
            return T::decode(self);
        };
        let optional = T::Repr::optional();
        // A concrete Wasm signature avoids boxing the key and flag. Node can
        // instead decode T in the local scope before returning from the call.
        #[cfg(target_family = "wasm")]
        return js!(return __rustier_own(@{object}, @{key}, @{optional}))
            .at(object.env())?
            .to();
        #[cfg(not(target_family = "wasm"))]
        return js!(T; return __rustier_own(@{object}, @{key}, @{optional})).at(object.env());
    }

    /// Reads the tag property `key` and returns its index in `variants`.
    ///
    /// Supply the enum's `name` for error messages and list the variant
    /// names in declaration order. `D` must match the index type passed
    /// to [`Encoder::variant`]. Read the selected variant's fields from
    /// this decoder, or use [`payload`](Self::payload) for a tuple variant.
    ///
    /// # Errors
    ///
    /// Returns an error if the tag is missing, unreadable or unknown.
    ///
    /// # Examples
    ///
    /// Reading the object written by [`Encoder::variant`]:
    ///
    /// ```
    /// # use rustier_js::{Decoder, JsError};
    /// # fn decode(input: &mut Decoder) -> Result<(), JsError> {
    /// let index = input.variant::<u8>("kind", "Location", &["Unknown", "Point"])?;
    /// if index == 1 {
    ///     let point = input.payload(|input| {
    ///         input.array(2)?;
    ///         Ok((input.field::<i32>("0")?, input.field::<i32>("1")?))
    ///     })?;
    ///     assert_eq!(point, (3, 4));
    /// }
    /// # Ok(()) }
    /// ```
    pub fn variant<D: Js + TryInto<usize>>(
        &mut self,
        key: &str,
        name: &str,
        variants: &[&str],
    ) -> Result<usize> {
        let tag = match self.0 {
            Source::Value(_) => self.field::<String>(key)?,
            Source::Bytes(_) => {
                let index = D::decode(self)?
                    .try_into()
                    .map_err(|_| JsError::new("invalid variant index"))?;
                if index < variants.len() {
                    return Ok(index);
                }
                String::decode(self)?
            }
        };
        variants
            .iter()
            .position(|&v| v == tag)
            .ok_or_else(|| JsError::new(format!("unknown {name} variant `{tag}`")))
    }

    /// Reads a tuple variant's `values` array with `read`.
    ///
    /// Use [`array`](Self::array) inside `read` to check the tuple length.
    ///
    /// # Errors
    ///
    /// Returns an error if `values` cannot be read or `read` fails.
    pub fn payload<T>(&mut self, read: impl FnOnce(&mut Decoder) -> Result<T>) -> Result<T> {
        match self.0 {
            Source::Bytes(_) => read(self),
            Source::Value(_) => self
                .field::<JsRef>("values")?
                .with_value(|value| read(&mut Decoder::value(value))),
        }
    }

    pub(crate) fn take(&mut self) -> Result<JsValue<'a>> {
        match std::mem::replace(&mut self.0, Source::Bytes(&[])) {
            Source::Value(value) => Ok(value),
            Source::Bytes(_) => Err(JsError::new("expected a JavaScript value")),
        }
    }
}

unsafe impl Js for JsRef {
    type Repr = Self;

    #[inline]
    fn encode(self, out: &mut Encoder) -> Result<()> {
        out.write_js_value(self)
    }

    fn decode(input: &mut Decoder) -> Result<Self> {
        Ok(input.take()?.retain())
    }
}

unsafe impl<T: Js> Js for Option<T> {
    type Repr = Option<T::Repr>;

    fn byte_size(&self) -> Result<usize> {
        match self {
            Some(value) => add(1, value.byte_size()?),
            None => Ok(1),
        }
    }

    fn encode(self, out: &mut Encoder) -> Result<()> {
        if out.is_binary() {
            out.write(&[u8::from(self.is_some())])?;
            if let Some(value) = self {
                value.encode(out)?;
            }
            return Ok(());
        }
        match self {
            Some(value) => value.encode(out),
            None => ().encode(out),
        }
    }

    fn decode(input: &mut Decoder) -> Result<Self> {
        let present = match &input.0 {
            Source::Bytes(_) => bool::decode(input)?,
            Source::Value(value) => {
                !matches!(value.type_of(), JsValueType::Undefined | JsValueType::Null)
            }
        };
        present.then(|| T::decode(input)).transpose()
    }
}

#[inline]
fn add(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b)
        .ok_or_else(|| JsError::new("value too large"))
}
