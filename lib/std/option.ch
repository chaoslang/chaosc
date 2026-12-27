enum Option<T> {
  Some(T),
  None
}

impl <T> Option<T> {
  fn unwrap(&self): T {
    match self {
      Some(v) => v,
      None => @panic(),
    }
  }

  fn unwrap_or(&self, default: T): T {
    match self {
      Some(v) => v,
      None => default
    } 
  }
}
