// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use smallvec::{Array, SmallVec};

use crate::abc::{Container, Keyed};
use crate::ctors::{WithCapacity, WithOne};
use crate::iter::{IntoIter, IntoValues, Iter, Values};
use crate::ops::{
    Capacity, CheckedPush, Clear, ContainsKey, Get, Len, Modify, Pop, Push, Put, Resize, Set,
    SetOrExpandTo, ShiftRemove,
};

impl<A: Array> Container for SmallVec<A> {
    type Value = A::Item;
}

impl<A: Array> Keyed for SmallVec<A> {
    type Key = usize;
}

impl<A: Array> WithCapacity for SmallVec<A> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        SmallVec::with_capacity(capacity)
    }
}

impl<A: Array> WithOne<A::Item> for SmallVec<A> {
    #[inline(always)]
    fn with_one(element: A::Item) -> Self {
        let mut small_vec = SmallVec::new();
        SmallVec::push(&mut small_vec, element);

        small_vec
    }
}

impl<A: Array> ContainsKey<usize> for SmallVec<A> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index < self.len()
    }
}

impl<A: Array> Get<usize> for SmallVec<A> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&A::Item> {
        self.as_slice().get(*index)
    }
}

impl<A: Array> Set<usize> for SmallVec<A> {
    type Output = ();

    #[inline(always)]
    fn set(&mut self, index: usize, value: A::Item) {
        self[index] = value;
    }
}

impl<A: Array> SetOrExpandTo<usize> for SmallVec<A>
where
    A::Item: Clone,
{
    type Output = Option<A::Item>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: A::Item) -> Option<A::Item> {
        if index < Len::len(self) {
            Some(core::mem::replace(&mut self[index], value))
        } else {
            Resize::resize(self, index + 1, value);

            None
        }
    }
}

impl<A: Array> Modify<usize> for SmallVec<A> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut A::Item),
    {
        f(&mut self[*index]);
    }
}

impl<A: Array> Push<usize> for SmallVec<A> {
    type Output = usize;

    #[inline(always)]
    fn push(&mut self, value: A::Item) -> usize {
        SmallVec::push(self, value);

        self.len() - 1
    }
}

impl<A: Array> CheckedPush<usize> for SmallVec<A> {
    type Output = usize;

    #[inline(always)]
    fn checked_push(&mut self, value: A::Item) -> Option<usize> {
        Some(Push::push(self, value))
    }
}

impl<A: Array> Pop for SmallVec<A> {
    #[inline(always)]
    fn pop(&mut self) -> Option<A::Item> {
        SmallVec::pop(self)
    }
}

impl<A: Array> ShiftRemove<usize> for SmallVec<A> {
    type Output = A::Item;

    #[inline(always)]
    fn shift_remove(&mut self, key: &usize) -> A::Item {
        SmallVec::remove(self, *key)
    }
}

impl<A: Array> Put<A::Item> for SmallVec<A> {
    #[inline(always)]
    fn put(&mut self, value: A::Item) -> Option<A::Item> {
        SmallVec::push(self, value);

        None
    }
}

impl<A: Array> Clear for SmallVec<A> {
    #[inline(always)]
    fn clear(&mut self) {
        SmallVec::clear(self);
    }
}

impl<A: Array> Len for SmallVec<A> {
    #[inline(always)]
    fn len(&self) -> usize {
        SmallVec::len(self)
    }
}

impl<A: Array> Capacity for SmallVec<A> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        SmallVec::capacity(self)
    }
}

impl<A: Array> Resize for SmallVec<A> {
    #[inline(always)]
    fn resize(&mut self, new_len: usize, value: A::Item)
    where
        A::Item: Clone,
    {
        SmallVec::resize(self, new_len, value);
    }
}

impl<'a, A: Array + 'a> Values<'a> for SmallVec<A>
where
    A::Item: 'a,
{
    type Values = core::slice::Iter<'a, A::Item>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        self.as_slice().iter()
    }
}

impl<A: Array> IntoValues for SmallVec<A> {
    type IntoValues = <SmallVec<A> as IntoIterator>::IntoIter;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        IntoIterator::into_iter(self)
    }
}

impl<'a, A: Array + 'a> Iter<'a, usize> for SmallVec<A>
where
    A::Item: 'a,
{
    type Iter = core::iter::Enumerate<core::slice::Iter<'a, A::Item>>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        self.as_slice().iter().enumerate()
    }
}

impl<A: Array> IntoIter<usize> for SmallVec<A> {
    type IntoIter = core::iter::Enumerate<<SmallVec<A> as IntoIterator>::IntoIter>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self).enumerate()
    }
}
