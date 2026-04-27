fn check_cyclic(module: i32) {
    println!("check if U({module}) is cyclic");
    let u_module = abstract_algebra::u(module);
    let is_cyclic_u_module = abstract_algebra::is_cyclic(&u_module, module, "*");

    println!(
        "---------> Is U({module}) cyclic? {} <----------",
        is_cyclic_u_module
    );
}
//test
fn main() {
    let range_n = 150;
    let module = 40;
    // for i in 3..=range_n {
    //     ab::inverse(i-1, i, 20, "m");
    // }
    let identity = 1;
    for x in 1..=module {
        abstract_algebra::inverse(x, module, identity, range_n, "m");
    }
    let identity = 25;
    for x in [5, 15, 25, 35] {
        abstract_algebra::inverse(x, module, identity, range_n, "m");
    }
    for x in [1, 9, 16, 22, 53, 74, 79, 81] {
        abstract_algebra::inverse(x, 91, 1, range_n, "m");
    }
    println!("\n******* order of element of a group ****************");
    //println!("the order of 24 in Z132 is: {}",abstract_algebra::order(240,132,"add"));
    let a: i32 = 7;
    let b: i32 = 137;
    println!(
        "are {} and {} coprime? {}",
        a.pow(3),
        b.pow(3),
        abstract_algebra::coprime(a.pow(3), b.pow(3))
    );
    println!("U(10)={:?}", abstract_algebra::u(10));
    println!("U(12)={:?}", abstract_algebra::u(12));
    println!("U(30)={:?}", abstract_algebra::u(30));
    println!("U(0)={:?}", abstract_algebra::u(0));
    println!("U(-12)={:?}", abstract_algebra::u(-12));
    let a: i32 = -6;
    let b: i32 = 5;
    println!("{}%{}:{}", a, b, a.rem_euclid(b));
    let res = abstract_algebra::order(11, 12, "+");
    println!("the order of {} in Z(12) is equal to: {} ", 6, res);

    for i in 8..40 {
        check_cyclic(i);
    }
}