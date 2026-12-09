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

pub trait TakeableOptional<T> {
    fn take(self: &mut Self) -> Self;
}

struct LinkedList<T: Copy> {
    data: T,
    next: Option<Box<LinkedList<T>>>,
}

struct Partition<T: Copy + PartialOrd> {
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
    fn take(self: &mut Option<Box<LinkedList<T>>>) -> Option<Box<LinkedList<T>>> {
        let mut ret = self.take();
        *self = ret.as_mut().unwrap().next.take();
        ret
    }
}

impl <T: Display + Copy> LinkedList<T> {
    #[allow(unused)]
    pub fn print(item: &Option<Box<LinkedList<T>>>) -> () {
        let mut cursor = item;
        let data = cursor.as_ref().unwrap().data;
        print!("{data}");
        cursor = &cursor.as_ref().unwrap().next;
        loop {
            match cursor {
                Some(x) => {
                    let data = x.data;
                    print!(", {data}");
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
        let mut head = LinkedList::create(min);
        let mut cursor = head.as_mut();
        let mut current = rand::random_range(min..=max);
        let mut count = 1;
        while count < len {
            cursor.as_mut().unwrap().next = LinkedList::create(rand::random_range(min..=max));
            count += 1;
            cursor = cursor.unwrap().next.as_mut();
        }
        head
    }
}

impl <T: Copy + PartialOrd> LinkedList<T> {
    fn partition(head: &mut Option<Box<LinkedList<T>>>, size: usize) -> (usize, Partition<T>) {
        let left_size: usize = size / 2;
        let right_size: usize = size - left_size;
        let mut left_counter: usize = 1;
        let mut left_end = head;
        while left_counter < left_size {
            left_end = &mut left_end.as_mut().unwrap().next;
            left_counter = left_counter + 1;
        }
        let right_side = left_end.as_mut().unwrap().next.take();
        let ret = (left_size, Partition{size: right_size, head: right_side});
        ret
    }

    fn merge(left: &mut Option<Box<LinkedList<T>>>, right: &mut Option<Box<LinkedList<T>>>) -> Option<Box<LinkedList<T>>> {
        let first_in_order = left.as_ref().unwrap().data <= right.as_ref().unwrap().data;
        let head_must_be: &mut Option<Box<LinkedList<T>>> = if first_in_order {
            &mut left.take()
        } else {
            &mut right.take()
        };
        let mut merged_head = borrow_mut_ref!(head_must_be);
        // Borrow from head.
        while let (Some(left_side), Some(right_side)) = (left.as_ref(), right.as_ref()) {
            if left_side.data <= right_side.data {
                merged_head.as_mut().unwrap().next = left.take();
            } else {
                merged_head.as_mut().unwrap().next = right.take()
            }
            merged_head = &mut merged_head.as_mut().unwrap().next;
        }
        if left.is_some() {
            merged_head.as_mut().unwrap().next = left.take();
        } else if right.is_some() {
            merged_head.as_mut().unwrap().next = right.take();
        }
        // Finish head borrow.
        head_must_be.take()
    }

    fn merge_sort_internal(mut head: &mut Option<Box<LinkedList<T>>>, size: usize) -> Option<Box<LinkedList<T>>> {
        if size <= 1 { return head.take(); }
        let mut parts = LinkedList::<T>::partition(&mut head, size);
        let mut part1 = LinkedList::<T>::merge_sort_internal(&mut head, parts.0);
        let mut part2 = LinkedList::<T>::merge_sort_internal(&mut parts.1.head, parts.1.size);
        LinkedList::<T>::merge(&mut part1, &mut part2)
    }

    fn merge_sort(head: &mut Option<Box<LinkedList<T>>>) -> () {
        let size: usize = head.as_ref().unwrap().len();
        *head = LinkedList::<T>::merge_sort_internal(head, size);
    }
}



fn main() {
    // let mut my_thing: Option<Box<LinkedList>> = LinkedList::create_random(1, 100, 20);
    let mut my_thing
        // : Option<Box<LinkedList<i32>>>
        = LinkedList::<usize>::create_random(0, 100, 20);
    print!("Unsorted: ");
    LinkedList::print(&my_thing); 
    LinkedList::merge_sort(&mut my_thing);
    print!("Sorted:   ");
    LinkedList::print(&my_thing); 
}
