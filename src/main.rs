use std::ops::{Add, Sub};
use std::fmt::Display;
use rand::distr::uniform::SampleUniform;

#[allow(unused)]
macro_rules! borrow_mut_ref_tuple {
    ( $( $x:expr ),* ) => {
        (
            $(&mut *$x,)* 
        )
    }
}

#[allow(unused)]
macro_rules! borrow_mut_ref {
    ( $x:expr  ) => {
        &mut *$x 
    }
}

pub trait MergeSortable<T: Copy + PartialOrd> {
    fn merge_sort(self: &mut Self) -> (); // In-place sorting.
    fn merge_sort_impl(self: &mut Self, size: usize) -> ();
    fn merge(self: &mut Self, right: &mut Self) -> ();
    fn partition(self: &mut Self, size: usize) -> (Partition<T>, Partition<T>);
}

pub trait TakeableOptional<T> {
    fn take_link(self: &mut Self) -> Self;
}

pub trait Printable<T: Display> {
    fn print(&self) -> ();
}

pub struct LinkedList<T: Copy> {
    data: T,
    next: Option<Box<LinkedList<T>>>,
}

pub struct Partition<T: Copy + PartialOrd> {
    size: usize,
    head: Option<Box<LinkedList<T>>>,
}

impl <T: Copy> LinkedList<T> {
    #[allow(unused)]
    fn create(data: T) -> Option<Box<LinkedList<T>>> {
        Some(Box::new(LinkedList::<T>{data: data.clone(), next: Option::<Box<LinkedList<T>>>::None}))
    }

    #[allow(unused)]
    fn len(self: &Box<Self>) -> usize {
        let mut cursor = Some(self);
        let mut len = 0;
        loop {
            match cursor {
                Some(ref x) => {
                    len += 1;
                    cursor = x.next.as_ref();
                },
                None => {
                    break;
                }
            }
        }
        len
    }
}

impl <T: Copy> TakeableOptional<T> for Option<Box<LinkedList<T>>> {
    #[allow(unused)]
    fn take_link(self: &mut Option<Box<LinkedList<T>>>) -> Option<Box<LinkedList<T>>> {
        let mut ret = self.take();
        *self = ret.as_mut().unwrap().next.take();
        ret
    }
}

impl <T: Display + Copy> Printable<T> for Option<Box<LinkedList<T>>> {
    #[allow(unused)]
    fn print(self: &Option<Box<LinkedList<T>>>) -> () {
        let mut cursor = self;
        let data = cursor.as_ref().unwrap().data;
        print!("{data}");
        cursor = &cursor.as_ref().unwrap().next;
        loop {
            match cursor {
                Some(x) => {
                    let data = x.data;
                    print!(" -> {data}");
                    cursor = &x.next;
                },
                None => {
                    println!();
                    break;
                }
            }
        }
    }
}

impl <T: Sub<Output = T> + PartialOrd + Copy> LinkedList<T> {
    #[allow(unused)]
    pub fn create_reverse(min: T, max: T, step: T) -> Option<Box<LinkedList<T>>> {
        let mut head = LinkedList::<T>::create(max);
        let mut cursor = head.as_mut();
        let mut current: T = max - step;
        while current > min {
            cursor.as_mut().unwrap().next = LinkedList::<T>::create(current);
            current = current - step;
            cursor = cursor.unwrap().next.as_mut();
        }
        cursor.as_mut().unwrap().next = LinkedList::<T>::create(current);
        cursor = cursor.unwrap().next.as_mut();
        head
    }
}

impl <T: Add<Output = T> + PartialOrd + Copy> LinkedList<T> {
    #[allow(unused)]
    pub fn create_sequential(min: T, max: T, step: T) -> Option<Box<LinkedList<T>>> {
        let mut head = LinkedList::<T>::create(min);
        let mut cursor = head.as_mut();
        let mut current = min + step;
        while current <= max {
            cursor.as_mut().unwrap().next = LinkedList::<T>::create(current);
            current = current + step;
            cursor = cursor.unwrap().next.as_mut();
        }
        head
    }
}

impl <T: SampleUniform + Copy + PartialOrd> LinkedList<T> {
    #[allow(unused)]
    pub fn create_random(min: T, max: T, len: usize) -> Option<Box<LinkedList<T>>> {
        let mut head = LinkedList::create(rand::random_range(min..=max));
        let mut cursor = head.as_mut();
        let mut count = 1;
        while count < len {
            cursor.as_mut().unwrap().next = LinkedList::create(rand::random_range(min..=max));
            count += 1;
            cursor = cursor.unwrap().next.as_mut();
        }
        head
    }
}

impl <T: Copy + PartialOrd> MergeSortable<T> for Option<Box<LinkedList<T>>> {
    fn merge_sort(self: &mut Option<Box<LinkedList<T>>>) -> () {
        let size: usize = self.as_ref().unwrap().len();
        self.merge_sort_impl(size);
    }

    fn merge_sort_impl(self: &mut Option<Box<LinkedList<T>>>, size: usize) -> () {
        if size <= 1 { return; }
        let mut parts = self.partition(size);
        parts.0.head.merge_sort_impl(parts.0.size);
        parts.1.head.merge_sort_impl(parts.1.size);
        parts.0.head.merge(&mut parts.1.head);
        *self = parts.0.head.take();
    }
    
    fn merge(self: &mut Option<Box<LinkedList<T>>>, right: &mut Option<Box<LinkedList<T>>>) -> () {
        let first_in_order = self.as_ref().unwrap().data <= right.as_ref().unwrap().data;
        let head_must_be: &mut Option<Box<LinkedList<T>>> = if first_in_order {
            &mut self.take_link() 
        } else {
            &mut right.take_link() 
        };
        let mut merged_head = borrow_mut_ref!(head_must_be);
        // Borrow from head.
        while let (Some(left_side), Some(right_side)) = (self.as_ref(), right.as_ref()) {
            if left_side.data <= right_side.data {
                merged_head.as_mut().unwrap().next = self.take_link();
            } else {
                merged_head.as_mut().unwrap().next = right.take_link();
            }
            merged_head = &mut merged_head.as_mut().unwrap().next;
        }
        if self.is_some() {
            merged_head.as_mut().unwrap().next = self.take();
        } else if right.is_some() {
            merged_head.as_mut().unwrap().next = right.take();
        }
        // Finish head borrow.
        *self = head_must_be.take();
    }
    
    fn partition(self: &mut Option<Box<LinkedList<T>>>, size: usize) -> (Partition<T>, Partition<T>) {
        let left_size: usize = size / 2;
        let right_size: usize = size - left_size;
        let mut left_counter: usize = 1;
        let mut left_end = borrow_mut_ref!(self);
        while left_counter < left_size {
            left_end = &mut left_end.as_mut().unwrap().next;
            left_counter = left_counter + 1;
        }
        let right_side = left_end.as_mut().unwrap().next.take();
        (Partition{size: left_size, head: self.take()}, Partition{size: right_size, head: right_side})
    }
}

fn main() {
    let mut my_thing = LinkedList::<usize>::create_random(0, 100, 20);
    print!("Unsorted: ");
    my_thing.print(); 
    my_thing.merge_sort();
    print!("Sorted:   ");
    my_thing.print(); 
}
