import "hi" as hi;

fn id<T>(x: T): T {
    x
}

trait Display {
    fn show(&self): string;
}

impl Display for string {
    fn show(&self): string {
        ""
    }
}

fn main(): i32 {
    var x = 5;


    let v = Vec {items: &3, count: 1, capacity: 3};

    x = if add(10, 1) > 1 {
        0
    } else {
        1
    };

    let opt = Option::Some(3);

    id(hi.ok())

    // var xx = 0
}

fn add(a: i32, b: i32): i32 {
    a + b
}
