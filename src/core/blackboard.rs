use std::{borrow::Cow, collections::HashMap, fmt};

/// Errors that can occur when reading from or writing to a [`Blackboard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlackboardError {
    /// The provided key string is empty.
    EmptyKey,
    /// The requested key was not found in the blackboard or any of its parents.
    KeyNotFound,
    /// The stored [`Value`] variant does not match the requested target type.
    TypeMismatch,
    /// The numeric value overflows or underflows the requested numeric type.
    OutOfRange,
}

impl fmt::Display for BlackboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => write!(f, "Key cannot be empty!"),
            Self::KeyNotFound => write!(f, "Key is not found!"),
            Self::TypeMismatch => write!(f, "Type mismatch!"),
            Self::OutOfRange => write!(f, "Out of range!"),
        }
    }
}

impl std::error::Error for BlackboardError {}

/// Represents a dynamically typed value stored inside a [`Blackboard`].
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A boolean flag.
    Bool(bool),
    /// A 64-bit signed integer.
    Int(i64),
    /// A 64-bit unsigned integer.
    UInt(u64),
    /// A 64-bit floating-point number.
    Float(f64),
    /// A heap-allocated UTF-8 string.
    Str(String),
    /// A 2D single-precision vector.
    Vec2([f32; 2]),
    /// A 3D single-precision vector.
    Vec3([f32; 3]),
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Self::Int(v as i64)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}
impl From<u32> for Value {
    fn from(v: u32) -> Self {
        Self::UInt(v as u64)
    }
}
impl From<u64> for Value {
    fn from(v: u64) -> Self {
        Self::UInt(v)
    }
}
impl From<usize> for Value {
    fn from(v: usize) -> Self {
        Self::UInt(v as u64)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self {
        Self::Float(v as f64)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Self::Str(v.to_owned())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Self::Str(v)
    }
}
impl From<[f32; 2]> for Value {
    fn from(v: [f32; 2]) -> Self {
        Self::Vec2(v)
    }
}
impl From<[f32; 3]> for Value {
    fn from(v: [f32; 3]) -> Self {
        Self::Vec3(v)
    }
}

/// Extracts a strongly typed value from a [`Value`] reference without implicit conversions.
pub trait FromBlackboardValue<'a>: Sized {
    /// Attempts to extract `Self` from `val`.
    ///
    /// # Errors
    ///
    /// Returns [`BlackboardError::TypeMismatch`] if `val` does not hold the expected variant.
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError>;
}

impl<'a> FromBlackboardValue<'a> for bool {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Bool(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for i64 {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Int(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for u64 {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::UInt(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for f64 {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Float(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for &'a str {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Str(v) => Ok(v.as_str()),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for [f32; 2] {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Vec2(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl<'a> FromBlackboardValue<'a> for [f32; 3] {
    fn from_value(val: &'a Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Vec3(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

/// Converts a numeric [`Value`] variant into a concrete Rust numeric type with bounds checking.
pub trait NumericTarget: Sized {
    /// Converts `val` into `Self`.
    ///
    /// # Errors
    ///
    /// * Returns [`BlackboardError::TypeMismatch`] if `val` is not a numeric variant.
    /// * Returns [`BlackboardError::OutOfRange`] if the value does not fit into `Self`.
    fn from_numeric_value(val: &Value) -> Result<Self, BlackboardError>;
}

macro_rules! impl_int_target {
    ($($t:ty),*) => {
        $(
            impl NumericTarget for $t {
                fn from_numeric_value(val: &Value) -> Result<Self, BlackboardError> {
                    match val {
                        Value::Int(v) => <$t>::try_from(*v).map_err(|_| BlackboardError::OutOfRange),
                        Value::UInt(v) => <$t>::try_from(*v).map_err(|_| BlackboardError::OutOfRange),
                        Value::Float(v) => {
                            if !v.is_finite() || *v < (<$t>::MIN as f64) || *v > (<$t>::MAX as f64) {
                                Err(BlackboardError::OutOfRange)
                            } else {
                                Ok(*v as $t)
                            }
                        }
                        _ => Err(BlackboardError::TypeMismatch),
                    }
                }
            }
        )*
    };
}

impl_int_target!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl NumericTarget for f32 {
    fn from_numeric_value(val: &Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Int(v) => Ok(*v as f32),
            Value::UInt(v) => Ok(*v as f32),
            Value::Float(v) => {
                if v.is_finite()
                    && (*v < f32::MIN as f64 || *v > f32::MAX as f64)
                {
                    Err(BlackboardError::OutOfRange)
                } else {
                    Ok(*v as f32)
                }
            }
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

impl NumericTarget for f64 {
    fn from_numeric_value(val: &Value) -> Result<Self, BlackboardError> {
        match val {
            Value::Int(v) => Ok(*v as f64),
            Value::UInt(v) => Ok(*v as f64),
            Value::Float(v) => Ok(*v),
            _ => Err(BlackboardError::TypeMismatch),
        }
    }
}

/// A hierarchical, type-safe key-value store shared across behavior tree nodes.
///
/// Child blackboards fall back to their parent scope on read operations while isolating
/// local writes.
///
/// # Examples
///
/// ```rust
/// use arcana::core::Blackboard;
///
/// let mut global_bb = Blackboard::new();
/// global_bb.set("alert_level", 3_i64).unwrap();
///
/// let mut agent_bb = Blackboard::with_parent(&global_bb);
/// agent_bb.set("hp", 85.5_f32).unwrap();
///
/// // Reads local keys directly and resolves missing keys from the parent scope
/// assert_eq!(agent_bb.get_exact::<f32>("hp").unwrap(), 85.5);
/// assert_eq!(agent_bb.get_exact::<i64>("alert_level").unwrap(), 3);
/// ```
pub struct Blackboard<'a> {
    data:   HashMap<Cow<'static, str>, Value>,
    parent: Option<&'a Blackboard<'a>>,
}

impl<'a> Default for Blackboard<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Blackboard<'a> {
    /// Creates an empty [`Blackboard`] without a parent.
    pub fn new() -> Self {
        Self {
            data:   HashMap::new(),
            parent: None,
        }
    }

    /// Creates an empty [`Blackboard`] with a parent.
    pub fn with_parent(parent: &'a Blackboard<'a>) -> Self {
        Self {
            data:   HashMap::new(),
            parent: Some(parent),
        }
    }

    /// Inserts or overwrites a value for the given `key`.
    ///
    /// # Errors
    ///
    /// Returns [`BlackboardError::EmptyKey`] if `key` is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use arcana::core::{Blackboard, BlackboardError};
    ///
    /// let mut bb = Blackboard::new();
    /// bb.set("health", 100)?;
    ///
    /// assert_eq!(bb.set("", 14.99), Err(BlackboardError::EmptyKey));
    /// # Ok::<(), BlackboardError>(())
    /// ```
    pub fn set<K, V>(&mut self, key: K, value: V) -> Result<(), BlackboardError>
    where
        K: Into<Cow<'static, str>>,
        V: Into<Value>,
    {
        let key = key.into();
        if key.is_empty() {
            return Err(BlackboardError::EmptyKey);
        }

        self.data.insert(key, value.into());
        Ok(())
    }

    /// Retrieves a value by `key` requiring an exact variant type match.
    ///
    /// # Errors
    ///
    /// * Returns [`BlackboardError::KeyNotFound`] if the key does not exist locally or in parents.
    /// * Returns [`BlackboardError::TypeMismatch`] if the stored value does not match `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// use arcana::core::{Blackboard, BlackboardError};
    ///
    /// let mut bb = Blackboard::new();
    /// bb.set("health", 100)?;
    ///
    /// let h: i64 = bb.get_exact("health")?;
    /// assert_eq!(h, 100);
    ///
    /// assert_eq!(bb.get_exact::<i64>("target"), Err(BlackboardError::KeyNotFound));
    /// assert_eq!(bb.get_exact::<bool>("health"), Err(BlackboardError::TypeMismatch));
    /// # Ok::<(), BlackboardError>(())
    /// ```
    pub fn get_exact<'b, T>(&'b self, key: &str) -> Result<T, BlackboardError>
    where
        T: FromBlackboardValue<'b>,
    {
        if let Some(val) = self.data.get(key) {
            return T::from_value(val);
        }
        match self.parent {
            Some(parent) => parent.get_exact(key),
            None => Err(BlackboardError::KeyNotFound),
        }
    }

    /// Retrieves a numeric value by `key`, converting between numeric types when within bounds.
    ///
    /// # Errors
    ///
    /// * Returns [`BlackboardError::KeyNotFound`] if the key does not exist locally or in parents.
    /// * Returns [`BlackboardError::TypeMismatch`] if the stored value is not numeric.
    /// * Returns [`BlackboardError::OutOfRange`] if the value overflows or underflows `T`.
    pub fn get_numeric<T: NumericTarget>(
        &self,
        key: &str,
    ) -> Result<T, BlackboardError> {
        if let Some(val) = self.data.get(key) {
            return T::from_numeric_value(val);
        }
        match self.parent {
            Some(parent) => parent.get_numeric(key),
            None => Err(BlackboardError::KeyNotFound),
        }
    }

    /// Returns `true` if `key` exists in this blackboard or any of its parents.
    pub fn has(&self, key: &str) -> bool {
        self.data.contains_key(key) || self.parent.is_some_and(|p| p.has(key))
    }

    /// Removes `key` from the local blackboard, returning its previous [`Value`] if present.
    ///
    /// Does not modify parent blackboards.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.data.remove(key)
    }

    /// Removes all entries from the local blackboard without affecting parent blackboards.
    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// Prints all local key-value pairs to standard output for debugging.
    pub fn debug_print(&self) {
        for (key, val) in &self.data {
            println!("Key: {key} -> {val:?}")
        }
    }
}

/// Abstracts reading typed inputs from a [`Blackboard`], dispatching numbers to
/// [`Blackboard::get_numeric`] and non-numeric types to [`Blackboard::get_exact`].
pub trait BlackboardInput<'a>: Sized {
    /// Extracts a value of type `Self` associated with `key` from `bb`.
    ///
    /// # Errors
    ///
    /// Propagates any [`BlackboardError`] returned by [`Blackboard::get_exact`] or
    /// [`Blackboard::get_numeric`].
    fn extract(
        bb: &'a Blackboard<'a>,
        key: &str,
    ) -> Result<Self, BlackboardError>;
}

macro_rules! impl_exact_input {
    ($($t:ty),*) => {
        $(
            impl<'a> BlackboardInput<'a> for $t {
                fn extract(bb: &'a Blackboard<'a>, key: &str) -> Result<Self, BlackboardError> {
                    bb.get_exact(key)
                }
            }
        )*
    };
}

impl_exact_input!(bool, &'a str, [f32; 2], [f32; 3]);

macro_rules! impl_numeric_input {
    ($($t:ty),*) => {
        $(
            impl<'a> BlackboardInput<'a> for $t {
                fn extract(bb: &'a Blackboard<'a>, key: &str) -> Result<Self, BlackboardError> {
                    bb.get_numeric(key)
                }
            }
        )*
    };
}

impl_numeric_input!(
    i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64
);
