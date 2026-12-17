// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc_::boxed::Box;

use crate::abc::{Container, Keyed};
use crate::ctors::WithOne;
use crate::iter::{IntoIter, IntoValues, Iter, Values};
use crate::ops::{ContainsKey, Get, Len, Modify, PushEvicting, Set, SetOrExpandTo};

impl<V> Container for Box<V> {
    type Value = V;
}

impl<V> Keyed for Box<V> {
    type Key = usize;
}

impl<V> WithOne<V> for Box<V> {
    #[inline(always)]
    fn with_one(value: V) -> Self {
        Box::new(value)
    }
}

impl<V> ContainsKey<usize> for Box<V> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index == 0
    }
}

impl<V> Get<usize> for Box<V> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&V> {
        if *index == 0 { Some(&**self) } else { None }
    }
}

impl<V> Set<usize> for Box<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, index: usize, value: V) -> Option<V> {
        assert_eq!(index, 0);
        Some(core::mem::replace(&mut *self, value))
    }
}

impl<V> SetOrExpandTo<usize> for Box<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: V) -> Option<V> {
        Set::set(self, index, value)
    }
}

impl<V> Modify<usize> for Box<V> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut V),
    {
        assert_eq!(*index, 0);
        f(&mut *self)
    }
}

impl<V> PushEvicting<V> for Box<V> {
    #[inline(always)]
    fn push_evicting(&mut self, value: V) -> Option<V> {
        Some(core::mem::replace(&mut *self, value))
    }
}

impl<V> Len for Box<V> {
    #[inline(always)]
    fn len(&self) -> usize {
        1
    }
}

impl<'a, V: 'a> Values<'a> for Box<V> {
    type Values = core::iter::Once<&'a V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        core::iter::once(self.as_ref())
    }
}

impl<V> IntoValues for Box<V> {
    type IntoValues = core::iter::Once<V>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        core::iter::once(*self)
    }
}

impl<'a, V: 'a> Iter<'a, usize> for Box<V> {
    type Iter = core::iter::Once<(usize, &'a V)>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        core::iter::once((0, self.as_ref()))
    }
}

impl<V> IntoIter<usize> for Box<V> {
    type IntoIter = core::iter::Enumerate<core::iter::Once<V>>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        core::iter::once(*self).enumerate()
    }
}
