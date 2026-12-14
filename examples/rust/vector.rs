//! Fixed-capacity vector with a fill pointer; no automatic growth.
struct Vector {
    slots: Vec<i32>,
    fill: usize,
}

impl Vector {
    fn new(capacity: usize) -> Self {
        Self { slots: vec![0; capacity], fill: 0 }
    }

    fn push(&mut self, value: i32) -> Option<usize> {
        if self.fill == self.slots.len() {
            return None;
        }
        let i = self.fill;
        self.slots[i] = value;
        self.fill += 1;
        Some(i)
    }

    fn pop(&mut self) -> Option<i32> {
        self.fill = self.fill.checked_sub(1)?;
        Some(self.slots[self.fill])
    }

    fn active(&self) -> &[i32] {
        &self.slots[..self.fill]
    }

    fn slot(&self, i: usize) -> Option<i32> {
        self.slots.get(i).copied()
    }
}

fn checks() {
    for capacity in 0..5 {
        for pattern in 0..256 {
            let (mut v, mut oracle) = (Vector::new(capacity), Vec::new());
            for i in 0..8 {
                if pattern & (1 << i) != 0 {
                    let expected = if oracle.len() == capacity { None } else {
                        let len = oracle.len();
                        oracle.push(i);
                        Some(len)
                    };
                    assert_eq!(v.push(i), expected);
                } else {
                    assert_eq!(v.pop(), oracle.pop());
                }
                assert_eq!(v.active(), oracle.as_slice());
            }
        }
    }
    let mut v = Vector::new(1);
    assert_eq!(v.push(7), Some(0));
    assert_eq!(v.pop(), Some(7));
    assert_eq!(v.slot(0), Some(7));
    assert!(v.active().is_empty());
    assert_eq!(v.slot(1), None);
}

#[test]
fn vector_checks() { checks(); }

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        checks();
        println!("1280 vector traces and retained-slot check passed.");
    } else {
        let mut v = Vector::new(3);
        v.push(4);
        v.push(9);
        let popped = v.pop().unwrap();
        println!("capacity=3 active={:?} popped={popped} inactive-slot={}", v.active(), v.slot(1).unwrap());
    }
}
