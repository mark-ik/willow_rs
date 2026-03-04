use core::fmt::{Debug, Write};
use core::ops::{
    Index, IndexMut, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive,
};
use core::{borrow::Borrow, fmt, ops::Deref};

use bytes::Bytes;

/// A slice of a [Path Component](https://willowprotocol.org/specs/data-model/index.html#Component).
///
/// This type statically enforces a [**m**ax\_**c**omponent\_**l**ength](https://willowprotocol.org/specs/data-model/index.html#max_component_length) of `MCL`. Otherwise, it is basically a regular `[u8]`.
///
/// This is an *unsized* type, meaning that it must always be used behind a pointer like `&` or [`Box`](std::boxed::Box).
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Component<const MCL: usize>([u8]);

impl<const MCL: usize> Component<MCL> {
    /// Creates a reference to a [`Component`] from a reference to a byte slice. Returns [`None`] if the slice is longer than `MCL`.
    ///
    /// Aside from checking the length, this is a cost-free conversion.
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert!(Component::<3>::new(b"yay").is_ok());
    /// assert!(Component::<3>::new(b"too_long").is_err());
    /// ```
    pub fn new(s: &[u8]) -> Result<&Self, InvalidComponentError> {
        if s.len() <= MCL {
            Ok(unsafe { Self::new_unchecked(s) })
        } else {
            Err(InvalidComponentError)
        }
    }

    /// Creates a reference to a [`Component`] from a reference to a byte slice, without verifying its length.
    ///
    /// This is a cost-free conversion.
    ///
    /// #### Safety
    ///
    /// Supplying a slice of length strictly greater than `MCL` may trigger undefined behavior,
    /// either immediately, or on any subsequent function invocation that operates on the resulting [`Component`].
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// let unchecked_component = unsafe { Component::<3>::new_unchecked(b"yay") };
    /// assert_eq!(unchecked_component.as_ref(), b"yay");
    /// ```
    pub unsafe fn new_unchecked(s: &[u8]) -> &Self {
        debug_assert!(s.len() <= MCL);
        unsafe { &*(s as *const [u8] as *const Self) }
    }

    /// Creates a mutable reference to a [`Component`] from a mutable reference to a byte slice. Returns [`None`] if the slice is longer than `MCL`.
    ///
    /// Aside from checking the length, this is a cost-free conversion.
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert!(Component::<3>::new_mut(&mut [b'y', b'a', b'y']).is_ok());
    /// assert!(Component::<3>::new_mut(&mut [b'n', b'o', b'p', b'e']).is_err());
    /// ```
    pub fn new_mut(s: &mut [u8]) -> Result<&mut Self, InvalidComponentError> {
        if s.len() <= MCL {
            Ok(unsafe { Self::new_mut_unchecked(s) })
        } else {
            Err(InvalidComponentError)
        }
    }

    /// Creates a mutable reference to a [`Component`] from a mutable reference to a byte slice, without verifying its length.
    ///
    /// This is a cost-free conversion.
    ///
    /// #### Safety
    ///
    /// Supplying a slice of length strictly greater than `MCL` may trigger undefined behavior,
    /// either immediately, or on any subsequent function invocation that operates on the resulting [`Component`].
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// let mut buf = [b'y', b'a', b'y'];
    /// let unchecked_component = unsafe { Component::<3>::new_mut_unchecked(&mut buf[..]) };
    /// assert_eq!(unchecked_component.as_ref(), &mut [b'y', b'a', b'y']);
    /// ```
    pub unsafe fn new_mut_unchecked(s: &mut [u8]) -> &mut Self {
        debug_assert!(s.len() <= MCL);
        unsafe { &mut *(s as *mut [u8] as *mut Self) }
    }

    /// Creates a `&'static` reference to the empty component.
    pub fn new_empty() -> &'static Self {
        unsafe { Self::new_unchecked(&[]) }
    }

    /// Returns the raw bytes of the component.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert_eq!(Component::<3>::new(b"yay").unwrap().as_bytes(), b"yay");
    /// ```
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Returns a mutable reference to the raw bytes of the component.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert_eq!(
    ///     Component::<3>::new_mut(&mut [b'y', b'a', b'y']).unwrap().as_bytes_mut(),
    ///     &mut [b'y', b'a', b'y'],
    /// );
    /// ```
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl<const MCL: usize> Deref for Component<MCL> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const MCL: usize> AsRef<[u8]> for Component<MCL> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl<const MCL: usize> Borrow<[u8]> for Component<MCL> {
    fn borrow(&self) -> &[u8] {
        &self.0
    }
}

impl<const MCL: usize> fmt::Debug for Component<MCL> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Component")
            .field(&ComponentFmtHelper::new(&self, true))
            .finish()
    }
}

impl<const MCL: usize> fmt::Display for Component<MCL> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ComponentFmtHelper::new(&self, true).fmt(f)
    }
}

impl<const MCL: usize> IndexMut<usize> for Component<MCL> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<const MCL: usize> Index<usize> for Component<MCL> {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const MCL: usize> Index<Range<usize>> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: Range<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeFrom<usize>> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeFrom<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeTo<usize>> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeTo<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeFull> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeFull) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeInclusive<usize>> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeInclusive<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeToInclusive<usize>> for Component<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeToInclusive<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

/// An owned [component](https://willowprotocol.org/specs/data-model/index.html#Component) of a Willow [Path](https://willowprotocol.org/specs/data-model/index.html#Path), using reference counting for cheap cloning. Typically obtained from a [`Path`](super::Path) instead of being created independently.
///
/// This type enforces a const-generic [maximum component length](https://willowprotocol.org/specs/data-model/index.html#max_component_length). Use the [`AsRef`], [`Deref`], or [`Borrow`] implementation to access wrapped the immutable byte slice.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct OwnedComponent<const MCL: usize>(pub(crate) Bytes);

impl<const MCL: usize> OwnedComponent<MCL> {
    /// Creates an [`OwnedComponent`] by copying data from a byte slice. Returns [`None`] if the slice is longer than `MCL`.
    ///
    /// #### Complexity
    ///
    /// Runs in `O(n)`, where `n` is the length of the slice. Performs a single allocation of `O(n)` bytes.
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert!(OwnedComponent::<3>::new(b"yay").is_ok());
    /// assert!(OwnedComponent::<3>::new(b"too_long").is_err());
    /// ```
    pub fn new(data: &[u8]) -> Result<Self, InvalidComponentError> {
        if data.len() <= MCL {
            Ok(unsafe { Self::new_unchecked(data) }) // Safe because we just checked the length.
        } else {
            Err(InvalidComponentError)
        }
    }

    /// Creates an [`OwnedComponent`] by copying data from a byte slice, without verifying its length.
    ///
    /// #### Safety
    ///
    /// Supplying a slice of length strictly greater than `MCL` may trigger undefined behavior,
    /// either immediately, or on any subsequent function invocation that operates on the resulting [`OwnedComponent`].
    ///
    /// #### Complexity
    ///
    /// Runs in `O(n)`, where `n` is the length of the slice. Performs a single allocation of `O(n)` bytes.
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// let unchecked_component = unsafe { OwnedComponent::<3>::new_unchecked(b"yay") };
    /// assert_eq!(unchecked_component.as_ref(), b"yay");
    /// ```
    pub unsafe fn new_unchecked(data: &[u8]) -> Self {
        debug_assert!(data.len() <= MCL);
        Self(Bytes::copy_from_slice(data))
    }

    /// Returns an empty [`OwnedComponent`].
    ///
    /// #### Complexity
    ///
    /// Runs in `O(1)`, performs no allocations.
    ///
    /// #### Examples
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// let empty_component = OwnedComponent::<3>::new_empty();
    /// assert_eq!(empty_component.as_ref(), &[]);
    /// assert_eq!(empty_component, OwnedComponent::<3>::default());
    /// ```
    pub fn new_empty() -> Self {
        Self(Bytes::new())
    }

    /// Returns the raw bytes of the component.
    ///
    /// ```
    /// use willow_data_model::prelude::*;
    /// assert_eq!(OwnedComponent::<3>::new(b"yay").unwrap().as_bytes(), b"yay");
    /// ```
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl<const MCL: usize> Deref for OwnedComponent<MCL> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}

impl<const MCL: usize> AsRef<[u8]> for OwnedComponent<MCL> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl<const MCL: usize> Borrow<[u8]> for OwnedComponent<MCL> {
    fn borrow(&self) -> &[u8] {
        self.0.borrow()
    }
}

impl<const MCL: usize> fmt::Debug for OwnedComponent<MCL> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OwnedComponent")
            .field(&ComponentFmtHelper::new(self, true))
            .finish()
    }
}

impl<const MCL: usize> fmt::Display for OwnedComponent<MCL> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        ComponentFmtHelper::new(self, true).fmt(f)
    }
}

impl<const MCL: usize> Index<usize> for OwnedComponent<MCL> {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const MCL: usize> Index<Range<usize>> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: Range<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeFrom<usize>> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeFrom<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeTo<usize>> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeTo<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeFull> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeFull) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeInclusive<usize>> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeInclusive<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

impl<const MCL: usize> Index<RangeToInclusive<usize>> for OwnedComponent<MCL> {
    type Output = Component<MCL>;

    fn index(&self, index: RangeToInclusive<usize>) -> &Self::Output {
        // SAFETY: This call to `Component::new_unchecked` is safe because
        // indexing into a slice of length at most MCL never yields a slice
        // of length greater than MCL.
        unsafe { Component::new_unchecked(&self.0[index]) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// An error arising from trying to construct a [`Component`] of length strictly greater than the `MCL` ([max\_component\_length](https://willowprotocol.org/specs/data-model/index.html#max_component_length)).
///
/// #### Example
///
/// ```
/// use willow_data_model::prelude::*;
/// assert_eq!(Component::<4>::new(b"too_long"), Err(InvalidComponentError));
/// ```
pub struct InvalidComponentError;

impl core::fmt::Display for InvalidComponentError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Length of a component exceeded the maximum component length"
        )
    }
}

impl core::error::Error for InvalidComponentError {}

pub(crate) struct ComponentFmtHelper<'a, T> {
    component: &'a T,
    /// If `true`, renders empty components as `"<empty>"`, if `false` renders them as `""` (the empty string).
    render_empty: bool,
}

impl<'a, T> ComponentFmtHelper<'a, T> {
    pub(crate) fn new(component: &'a T, render_empty: bool) -> Self {
        Self {
            component,
            render_empty,
        }
    }
}

impl<'a, T> fmt::Debug for ComponentFmtHelper<'a, T>
where
    T: AsRef<[u8]>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.component.as_ref().is_empty() {
            if self.render_empty {
                write!(f, "<empty>")
            } else {
                Ok(())
            }
        } else {
            for byte in self.component.as_ref().iter() {
                percent_encode_fmt(f, *byte)?;
            }
            Ok(())
        }
    }
}

fn byte_is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.' || byte == b'_' || byte == b'~'
}

fn percent_encode_fmt(f: &mut fmt::Formatter<'_>, byte: u8) -> fmt::Result {
    if byte_is_unreserved(byte) {
        f.write_char(unsafe { char::from_u32_unchecked(byte as u32) })
    } else {
        f.write_char('%')?;
        let low = byte & 0b0000_1111;
        let high = byte >> 4;
        f.write_char(char::from_digit(high as u32, 16).unwrap())?;
        f.write_char(char::from_digit(low as u32, 16).unwrap())
    }
}

#[test]
#[cfg(feature = "std")]
fn test_fmt() {
    assert_eq!(
        &format!("{}", Component::<17>::new(b"").unwrap()),
        "<empty>"
    );
    assert_eq!(&format!("{}", Component::<17>::new(b" ").unwrap()), "%20");
    assert_eq!(
        &format!("{}", Component::<17>::new(b".- ~_ab190%/").unwrap()),
        ".-%20~_ab190%25%2f"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Component tests

    #[test]
    fn index_mut() {
        let base = &mut [b'y', b'a', b'y'];
        let slice = &mut [b'y', b'a', b'y'][..];
        let compo = Component::<8>::new_mut(base).unwrap();

        compo[0] = b'b';
        slice[0] = b'b';

        assert_eq!(&b"bay"[..], slice);
        assert_eq!(&b"bay"[..], compo.as_bytes());
    }

    #[test]
    fn index() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(slice[1], compo[1]);
        assert_eq!(slice[5], compo[5]);
    }

    #[test]
    #[should_panic]
    fn index_out_of_bound() {
        let compo = Component::<8>::new(b"sunshine").unwrap();
        let _ = &compo[8];
    }

    #[test]
    fn range() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[1..3], compo[1..3].as_bytes());
    }

    #[test]
    fn range_0_0() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[0..0], compo[0..0].as_bytes());
    }

    #[test]
    fn rangefull() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(slice, compo[..].as_bytes());
    }

    #[test]
    fn rangefrom() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[1..], compo[1..].as_bytes());
    }

    #[test]
    fn rangeto() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[..3], compo[..3].as_bytes());
    }

    #[test]
    #[should_panic]
    #[allow(clippy::reversed_empty_ranges)]
    fn range_start_bigger_than_end() {
        let compo = Component::<8>::new(b"sunshine").unwrap();
        let _ = &compo[2..1];
    }

    #[test]
    fn rangefrom_start_equal_component() {
        let slice = &b"sunshine"[..];
        let compo = Component::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[8..], compo[8..].as_bytes());
    }

    #[test]
    #[should_panic]
    fn rangefrom_start_bigger_than_component() {
        let compo = Component::<8>::new(b"sunshine").unwrap();
        let _ = &compo[9..];
    }

    #[test]
    #[should_panic]
    fn rangeto_end_bigger_than_component() {
        let compo = Component::<8>::new(b"sunshine").unwrap();
        let _ = &compo[..9];
    }

    // OwnedComponent tests

    #[test]
    fn owned_index() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(slice[1], compo[1]);
        assert_eq!(slice[5], compo[5]);
    }

    #[test]
    #[should_panic]
    fn owned_index_out_of_bound() {
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        let _ = &compo[8];
    }

    #[test]
    fn owned_range() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[1..3], compo[1..3].as_bytes());
    }

    #[test]
    fn owned_range_0_0() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[0..0], compo[0..0].as_bytes());
    }

    #[test]
    fn owned_rangefull() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(slice, compo[..].as_bytes());
    }

    #[test]
    fn owned_rangefrom() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[1..], compo[1..].as_bytes());
    }

    #[test]
    fn owned_rangeto() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[..3], compo[..3].as_bytes());
    }

    #[test]
    #[should_panic]
    #[allow(clippy::reversed_empty_ranges)]
    fn owned_range_start_bigger_than_end() {
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        let _ = &compo[2..1];
    }

    #[test]
    fn owned_rangefrom_start_equal_component() {
        let slice = &b"sunshine"[..];
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        assert_eq!(&slice[8..], compo[8..].as_bytes());
    }

    #[test]
    #[should_panic]
    fn owned_rangefrom_start_bigger_than_component() {
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        let _ = &compo[9..];
    }

    #[test]
    #[should_panic]
    fn owned_rangeto_end_bigger_than_component() {
        let compo = OwnedComponent::<8>::new(b"sunshine").unwrap();
        let _ = &compo[..9];
    }
}
