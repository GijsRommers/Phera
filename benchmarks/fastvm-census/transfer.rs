#![forbid(unsafe_code)]
use phera_value::Value;
use std::hint::black_box;

fn each(mut mask: u64, mut visit: impl FnMut(usize)) {
    while mask != 0 {
        visit(mask.trailing_zeros() as usize);
        mask &= mask - 1;
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let regions: Vec<(u64, u64)> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| {
            let (r, w) = line.split_once(' ').unwrap();
            (r.parse().unwrap(), w.parse().unwrap())
        })
        .collect();
    let mut vm: [Option<Value>; 64] = std::array::from_fn(|i| {
        Some(if i % 2 == 0 {
            Value::String("input".into())
        } else {
            Value::Int(i as i64)
        })
    });
    let mut tags = [0u8; 64];
    let mut bits = [0u64; 64];
    // Optimistic shadow values: heap payloads remain in their original slots.
    // The dirty set already holds representative results of the same kinds.
    for (i, v) in vm.iter().enumerate() {
        (tags[i], bits[i]) = pack(v, i);
    }
    for _ in 0..1000 {
        for &(reads, writes) in &regions {
            each(reads, |i| (tags[i], bits[i]) = pack(&vm[i], i));
            black_box((&mut tags, &mut bits));
            each(writes, |i| match tags[i] {
                1 => vm[i] = Some(Value::Int(bits[i] as i64)),
                2 if bits[i] != i as u64 => vm[i] = vm[bits[i] as usize].clone(),
                2 => (),
                _ => vm[i] = None,
            });
            black_box(&mut vm);
        }
    }
}

fn pack(v: &Option<Value>, i: usize) -> (u8, u64) {
    match v {
        Some(Value::Int(x)) => (1, *x as u64),
        Some(_) => (2, i as u64),
        None => (0, 0),
    }
}
