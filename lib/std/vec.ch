struct Vec <T> {
  items: *T,
  count: u64,
  capacity: u64,
}

fn ok(): i32 {
  0
}

impl <T> Vec {
  fn new(): Self {
    Vec {
      items: &0,
      count: 0,
      capacity: 0
    }
  }

  fn push(&mut self, item: T): void {
    @todo("not implemented yet!")
  }

  fn get(&self, idx: u64): Option<T> {
    Option::<T>::Some(self.items[idx])
  }

  fn of(...items: T): Vec {
    var vec = Vec::new();

    var i = 0;
    while i < vec.count {
      vec.push(items[i])
    }
    vec
  }
}
