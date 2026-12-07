use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ops::{BitAnd, BitOr};

pub trait BitSet<K, T>
where
    K: Copy,
    T: Copy {

    fn new() -> Self;
    fn from_data(data: T) -> Self;

    fn get_data(&self) -> T;
    fn size(&self) -> u8;

    fn contains(&self, k: K) -> bool;

    fn insert(&mut self, k: K);
    fn insert_all(&mut self, other: &Self);

    fn remove(&mut self, k: K);
    fn remove_all(&mut self, other: &Self);

    fn complement(&self) -> Self;

    fn first(&self) -> Option<K>;

    fn last(&self) -> Option<K>;

    fn nonempty_intersection(&self, other: &Self) -> bool;

    fn union(left: &Self, right: &Self) -> Self
    where T: Copy + BitOr<Output = T>, Self: Sized
    {
        let data = left.get_data() | right.get_data();
        Self::from_data(data)
    }

    fn intersection(left: &Self, right: &Self) -> Self
    where T: Copy + BitAnd<Output = T>, Self: Sized
    {
        let data = left.get_data() & right.get_data();
        Self::from_data(data)
    }

    // gives the cells that are only in (left, right)
    fn unique_split(left: &Self, right: &Self) -> (Self, Self)
    where T: Copy + BitAnd<Output = T>, Self: Copy + Sized
    {
        let intersection = Self::intersection(left, right);
        let mut new_left = left.clone();
        new_left.remove_all(&intersection);
        let mut new_right = right.clone();
        new_right.remove_all(&intersection);
        (new_left, new_right)
    }

    fn standard_cmp(&self, other: &Self) -> Ordering
    where T: Ord + Copy
    {
        let size_cmp = self.size().cmp(&other.size());
        if size_cmp == Ordering::Equal {
            self.get_data().cmp(&other.get_data())
        } else {
            size_cmp
        }
    }
}

pub trait IterHelp {
    fn next(&self) -> Self;
    fn first() -> Self;
    fn last() -> Self;
}

pub struct BitSetIter<K, T, S>
where
    K: Copy + IterHelp,
    T: Copy,
    S: BitSet<K, T> {
    bitset: S,
    prev: K,
    remaining: u8,
    _t: PhantomData<T>,
}

impl<K, T, S> BitSetIter<K, T, S>
where
    K: Copy + IterHelp,
    T: Copy,
    S: BitSet<K, T> {
    pub fn new(bitset: S) -> Self {
        let remaining = bitset.size();
        let first = bitset.first().unwrap_or(K::first());
        Self {
            bitset,
            prev: first,
            remaining,
            _t: PhantomData,
        }
    }
}

impl<K, T, S> Iterator for BitSetIter<K, T, S>
where
    K: Copy + IterHelp,
    T: Copy,
    S: BitSet<K, T> {
    type Item = K;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            None
        } else {
            while !self.bitset.contains(self.prev) {
                self.prev = self.prev.next();
            }
            let next = self.prev;
            self.remaining -= 1;
            self.prev = next.next();
            Some(next)
        }
    }
}
