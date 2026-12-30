// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use arrayvec::ArrayVec;

use crate::abc::{Container, Keyed};
use crate::ctors::WithOne;
use crate::iter::{IntoIter, IntoValues, Iter, Values};
use crate::ops::{
    Capacity, CheckedPush, Clear, ContainsKey, Get, Len, Modify, Pop, Push, Put, Set, ShiftRemove,
};

impl<T, const CAP: usize> Container for ArrayVec<T, CAP> {
    type Value = T;
}

impl<T, const CAP: usize> Keyed for ArrayVec<T, CAP> {
    type Key = usize;
}

impl<T, const CAP: usize> WithOne<T> for ArrayVec<T, CAP> {
    #[inline(always)]
    fn with_one(element: T) -> Self {
        let mut array_vec = ArrayVec::new();
        ArrayVec::push(&mut array_vec, element);

        array_vec
    }
}

impl<T, const CAP: usize> ContainsKey<usize> for ArrayVec<T, CAP> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index < self.len()
    }
}

impl<T, const CAP: usize> Get<usize> for ArrayVec<T, CAP> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&T> {
        self.as_slice().get(*index)
    }
}

impl<T, const CAP: usize> Set<usize> for ArrayVec<T, CAP> {
    type Output = ();

    #[inline(always)]
    fn set(&mut self, index: usize, value: T) {
        self[index] = value;
    }
}

// TODO: `SetOrExpandTo` for `ArrayVec` -- `ArrayVec` lacks `.resize()`, so we
// should upstream it first.

impl<T, const CAP: usize> Modify<usize> for ArrayVec<T, CAP> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut T),
    {
        f(&mut self[*index]);
    }
}

impl<T, const CAP: usize> Push for ArrayVec<T, CAP> {
    type Output = usize;

    #[inline(always)]
    fn push(&mut self, value: T) -> Self::Output {
        let index = self.len();

        self.push(value);

        index
    }
}

impl<T, const CAP: usize> CheckedPush for ArrayVec<T, CAP> {
    type Output = usize;

    #[inline(always)]
    fn checked_push(&mut self, value: T) -> Option<usize> {
        let index = self.len();

        if ArrayVec::try_push(self, value).is_ok() {
            Some(index)
        } else {
            None
        }
    }
}

impl<T, const CAP: usize> Pop for ArrayVec<T, CAP> {
    #[inline(always)]
    fn pop(&mut self) -> Option<T> {
        ArrayVec::pop(self)
    }
}

impl<T, const CAP: usize> ShiftRemove<usize> for ArrayVec<T, CAP> {
    type Output = T;

    #[inline(always)]
    fn shift_remove(&mut self, key: &usize) -> T {
        ArrayVec::remove(self, *key)
    }
}

impl<T, const CAP: usize> Put<T> for ArrayVec<T, CAP> {
    #[inline(always)]
    fn put(&mut self, value: T) -> Option<T> {
        ArrayVec::push(self, value);

        None
    }
}

impl<T, const CAP: usize> Clear for ArrayVec<T, CAP> {
    #[inline(always)]
    fn clear(&mut self) {
        ArrayVec::clear(self);
    }
}

impl<T, const CAP: usize> Len for ArrayVec<T, CAP> {
    #[inline(always)]
    fn len(&self) -> usize {
        ArrayVec::len(self)
    }
}

impl<T, const CAP: usize> Capacity for ArrayVec<T, CAP> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        ArrayVec::capacity(self)
    }
}

impl<'a, T: 'a, const CAP: usize> Values<'a> for ArrayVec<T, CAP> {
    type Values = core::slice::Iter<'a, T>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        self.as_slice().iter()
    }
}

impl<T, const CAP: usize> IntoValues for ArrayVec<T, CAP> {
    type IntoValues = <ArrayVec<T, CAP> as IntoIterator>::IntoIter;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        IntoIterator::into_iter(self)
    }
}

impl<'a, T: 'a, const CAP: usize> Iter<'a, usize> for ArrayVec<T, CAP> {
    type Iter = core::iter::Enumerate<core::slice::Iter<'a, T>>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        self.as_slice().iter().enumerate()
    }
}

impl<T, const CAP: usize> IntoIter<usize> for ArrayVec<T, CAP> {
    type IntoIter = core::iter::Enumerate<<ArrayVec<T, CAP> as IntoIterator>::IntoIter>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self).enumerate()
    }
}
