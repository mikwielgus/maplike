// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `One`, a collection that holds always exactly one element.

use crate::abc::{Container, Keyed};
use crate::ctors::WithOne;
use crate::iter::{IntoIter, IntoValues, Iter, Values};
use crate::ops::{ContainsKey, Get, Len, Modify, Put, Set, SetOrExpandTo};

/// A collection that holds exactly one element.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct One<V> {
    value: V,
}

impl<V> One<V> {
    /// Create a new always-single-valued collection.
    pub fn new(value: V) -> Self {
        Self { value }
    }
}

impl<V> AsRef<V> for One<V> {
    #[inline(always)]
    fn as_ref(&self) -> &V {
        &self.value
    }
}

impl<V> AsMut<V> for One<V> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut V {
        &mut self.value
    }
}

impl<V> Container for One<V> {
    type Value = V;
}

impl<V> Keyed for One<V> {
    type Key = usize;
}

impl<V> WithOne<V> for One<V> {
    #[inline(always)]
    fn with_one(value: V) -> Self {
        One::with_one(value)
    }
}

impl<V> One<V> {
    /// Construct a collection containing only the given element.
    #[inline(always)]
    pub fn with_one(value: V) -> Self {
        Self::new(value)
    }
}

impl<V> ContainsKey<usize> for One<V> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        One::contains_key(self, index)
    }
}

impl<V> One<V> {
    /// Returns true if the container contains a value under the specified key.
    #[inline(always)]
    pub fn contains_key(&self, index: &usize) -> bool {
        *index == 0
    }
}

impl<V> Get<usize> for One<V> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&V> {
        One::get(self, index)
    }
}

impl<V> One<V> {
    /// Returns a reference to the value corresponding to the key.
    #[inline(always)]
    pub fn get(&self, index: &usize) -> Option<&V> {
        if *index == 0 { Some(&self.value) } else { None }
    }
}

impl<V> Set<usize> for One<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, index: usize, value: V) -> Option<V> {
        One::set(self, index, value)
    }
}

impl<V> One<V> {
    /// Set the value of an already existing element under a key.
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: V) -> Option<V> {
        assert_eq!(index, 0);
        Some(core::mem::replace(&mut self.value, value))
    }
}

impl<V> SetOrExpandTo<usize> for One<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: V) -> Option<V> {
        One::set_or_expand_to(self, index, value)
    }
}

impl<V> One<V> {
    /// If key is in range, set the value. Otherwise, expand collection by repeating
    /// value until key.
    #[inline(always)]
    pub fn set_or_expand_to(&mut self, index: usize, value: V) -> Option<V> {
        self.set(index, value)
    }
}

impl<V> Modify<usize> for One<V> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnMut(&mut V),
    {
        One::modify(self, index, f)
    }
}

impl<V> One<V> {
    /// Modify the value under key with a closure.
    #[inline(always)]
    pub fn modify<F>(&mut self, index: &usize, mut f: F)
    where
        F: FnMut(&mut V),
    {
        assert_eq!(*index, 0);
        f(&mut self.value)
    }
}

// No implementation of `Remove` because there is always exactly one element.
// Removing an element would violate this invariant property.

impl<V> Put<V> for One<V> {
    #[inline(always)]
    fn put(&mut self, value: V) -> Option<V> {
        One::put(self, value)
    }
}

impl<V> One<V> {
    /// Put a new value in the container.
    #[inline(always)]
    pub fn put(&mut self, value: V) -> Option<V> {
        Some(core::mem::replace(&mut self.value, value))
    }
}

// No implementation of `Clear` for the same reason as `Remove`.

impl<V> Len for One<V> {
    #[inline(always)]
    fn len(&self) -> usize {
        One::len(self)
    }
}

impl<V> One<V> {
    /// Returns the number of elements in the container. (always 1)
    #[inline(always)]
    pub fn len(&self) -> usize {
        1
    }

    /// Returns `true` if the container contains no elements. (always false)
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        false
    }
}

impl<'a, V: 'a> Values<'a> for One<V> {
    type Values = core::iter::Once<&'a V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        One::values(self)
    }
}

impl<V> One<V> {
    /// Borrow the collection and yield values.
    #[inline(always)]
    pub fn values(&self) -> core::iter::Once<&V> {
        core::iter::once(&self.value)
    }
}

impl<V> IntoValues for One<V> {
    type IntoValues = core::iter::Once<V>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        One::into_values(self)
    }
}

impl<V> One<V> {
    /// Consume the collection and yield owned values.
    #[inline(always)]
    pub fn into_values(self) -> core::iter::Once<V> {
        core::iter::once(self.value)
    }
}

impl<'a, V: 'a> Iter<'a, usize> for One<V> {
    type Iter = core::iter::Once<(usize, &'a V)>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        One::iter(self)
    }
}

impl<V> One<V> {
    /// Borrow the collection and yield key-value pairs.
    #[inline(always)]
    pub fn iter(&self) -> core::iter::Once<(usize, &V)> {
        core::iter::once((0, &self.value))
    }
}

impl<V> IntoIter<usize> for One<V> {
    type IntoIter = core::iter::Enumerate<core::iter::Once<V>>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self)
    }
}

impl<V> IntoIterator for One<V> {
    type Item = (usize, V);
    type IntoIter = core::iter::Enumerate<core::iter::Once<V>>;

    /// Consume the collection and yield owned key-value pairs.
    #[inline(always)]
    fn into_iter(self) -> core::iter::Enumerate<core::iter::Once<V>> {
        core::iter::once(self.value).enumerate()
    }
}
