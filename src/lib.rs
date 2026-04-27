pub fn mod_ab(x: i32, n: i32) -> i32 {
    x.rem_euclid(n)
}

pub fn inverse(x: i32, module: i32, identity: i32, max: i32, _op: &str) {
    for k in 1..=max {
        if mod_ab(k * x, module) == identity {
            println!("the inverse of {} mod({}) is: {}", x, module, k);
            return;
        }
    }
    println!("there isn't an inverse for {}", x);
}

// pub fn order(x: i32, module: i32, op: &str) -> u32{
//     let mut n = 1;
//     let mut res = -1;
//     while res != 0 {
//
//         if op.eq("addition"){
//             res = mod_ab(x * n as i32, module);
//         }
//         else {
//             res = mod_ab(x.pow(n), module);
//         }
//         n = n + 1;
//         if n > 10 {
//             n = 0;
//             break;
//
//         }
//     }
//     n-1
//
// }
pub fn is_generator(el: i32, sub_group: Vec<i32>, group: &[i32]) -> bool {
    let mut res = true;
    for item in group.iter() {
        if !sub_group.contains(item) {
            res = false;
        }
    }
    println!("{el} is a generator? {res}");
    if res {
        println!("the cyclic group is <{:?}>", sub_group.get(1).unwrap());
    }
    res
}

pub fn subgroup_generator(x: i32, module: i32, ord: i32, op: &str) -> Vec<i32> {
    let mut v = vec![];
    for i in 0..ord {
        if op.eq("*") {
            v.push(mod_ab(x.pow(i as u32), module));
        } else {
            v.push(i * x);
        }
    }
    //println!("subgroup:{:#?}", v);
    v
}

pub fn is_cyclic(group: &[i32], module: i32, op: &str) -> bool {
    let mut is_cyclic_group = false;
    let mut is_gen = true;
    for x in group.iter() {
        let ord = order(*x, module, op);
        if ord > 0 {
            let subgroup = subgroup_generator(*x, module, ord, op);
            is_gen = is_generator(*x, subgroup, group);
        }
        if is_gen {
            is_cyclic_group = true;
        }
    }

    is_cyclic_group
}

pub fn order(x: i32, module: i32, op: &str) -> i32 {
    let mut n: i32 = 0;
    let mut res = -1;

    if op.eq("+") {
        while res != 0 {
            n += 1;
            let product = safe_mul(x, n as u32);
            if product == -1 {
                n = 0;
                break;
            }
            res = mod_ab(product, module);
        }
    } else if op.eq("*") {
        while res != 1 {
            // Controllo per overflow nell'elevamento a potenza
            n += 1;
            let power = safe_pow(x, n as u32);
            if power == -1 {
                n = 0;
                break;
            }
            res = mod_ab(power, module);
        }
    }
    n
}

pub fn order_old(x: i32, module: i32, op: &str) -> Result<String, String> {
    let mut n = 0;
    let mut res = -1;

    if op.eq("+") {
        while res != 0 {
            n += 1;
            let product = safe_mul(x, n);
            if product == -1 {
                n = 0;
                break;
            }
            res = mod_ab(product, module);
        }
    } else if op.eq("*") {
        while res != 1 {
            // Controllo per overflow nell'elevamento a potenza
            n += 1;
            let power = safe_pow(x, n);
            if power == -1 {
                n = 0;
                break;
            }
            res = mod_ab(power, module);
        }
    }
    let mut s = String::from("infinite");
    if n > 0 {
        s = n.to_string();
    }
    Ok(s)
}

fn safe_pow(x: i32, n: u32) -> i32 {
    // Controllo per overflow nella moltiplicazione
    x.checked_pow(n).unwrap_or(-1)
}

fn safe_mul(x: i32, n: u32) -> i32 {
    // Control per overflow nell'addizione'
    x.checked_mul(n as i32).unwrap_or(-1)
}

pub fn coprime(x: i32, y: i32) -> bool {
    let mut res = false;
    if mod_ab(x, y) == 0 || (mod_ab(y, x) == 0) {
        res = true
    } else {
        let min = x.min(y);
        for i in 2..min {
            if (mod_ab(x, i) == 0) & (mod_ab(y, i) == 0) {
                res = true;
                break;
            }
        }
    }
    res
}

pub fn u(n: i32) -> Vec<i32> {
    if n == 0 {
        return vec![];
    }
    let mut v = vec![1];
    let m = n;
    for i in 2..m.abs() {
        if !coprime(i, n) {
            v.push(i);
        }
    }
    v
}
