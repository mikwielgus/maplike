// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc_::collections::BinaryHeap;

use crate::abc::Container;
use crate::ctors::{WithCapacity, WithOne};
use crate::iter::{IntoValues, Values};
use crate::ops::{Capacity, CheckedPush, Clear, Len, PopMax, Push, Put};

impl<T> Container for BinaryHeap<T> {
    type Value = T;
}

impl<T: Ord> WithCapacity for BinaryHeap<T> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        BinaryHeap::with_capacity(capacity)
    }
}

impl<T: Ord> WithOne<T> for BinaryHeap<T> {
    #[inline(always)]
    fn with_one(element: T) -> Self {
        let mut heap = BinaryHeap::new();
        BinaryHeap::push(&mut heap, element);

        heap
    }
}

impl<T: Ord> Push<()> for BinaryHeap<T> {
    type Output = ();

    #[inline(always)]
    fn push(&mut self, value: T) -> () {
        BinaryHeap::push(self, value);
    }
}

impl<T: Ord> CheckedPush<()> for BinaryHeap<T> {
    type Output = ();

    #[inline(always)]
    fn checked_push(&mut self, value: T) -> Option<()> {
        BinaryHeap::push(self, value);

        Some(())
    }
}

impl<T: Ord> PopMax for BinaryHeap<T> {
    #[inline(always)]
    fn pop_max(&mut self) -> Option<T> {
        BinaryHeap::pop(self)
    }
}

impl<T: Ord> Put<T> for BinaryHeap<T> {
    #[inline(always)]
    fn put(&mut self, value: T) -> Option<T> {
        BinaryHeap::push(self, value);

        None
    }
}

impl<T> Clear for BinaryHeap<T> {
    #[inline(always)]
    fn clear(&mut self) {
        BinaryHeap::clear(self);
    }
}

impl<T> Len for BinaryHeap<T> {
    #[inline(always)]
    fn len(&self) -> usize {
        BinaryHeap::len(self)
    }
}

impl<T> Capacity for BinaryHeap<T> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        BinaryHeap::capacity(self)
    }
}

impl<'a, T: Ord + 'a> Values<'a> for BinaryHeap<T> {
    type Values = alloc_::collections::binary_heap::Iter<'a, T>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        BinaryHeap::iter(self)
    }
}

impl<T: Ord> IntoValues for BinaryHeap<T> {
    type IntoValues = alloc_::collections::binary_heap::IntoIter<T>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        IntoIterator::into_iter(self)
    }
}
