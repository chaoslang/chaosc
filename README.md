
# Get Started!

- Requires [Cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html) and [Git](https://git-scm.com/)

```bash
  git clone https://github.com/chaoslang/chaosc.git
  cd chaosc/
  cargo install --path .
  # make sure that `~/.cargo/bin` is on `PATH`
  chaosc main.ch --dump-ast
```

### Sample
```rs
  fn main(): i32 {
    let exit = Option::<i32>::Some(0);

    exit.unwrap()
    // returns 0 !!
  }  
```

### Done
- [x] Lexer
- [x] Parser
  
#### in Progress
- [ ] Declarative checker
- [ ] Semantic
#### not-started
- [ ] Lowering
- [ ] Codegen
- [ ] Tooling
