use std::{cell::RefCell, fs::File, io::Read, rc::Rc};

struct ListNode {
    value: String,
    next: Option<Rc<RefCell<ListNode>>>,
}

fn main() -> std::io::Result<()> {
    // roygbv
    let mut f = File::open("data/input.txt")?;
    let mut data = String::new();
    f.read_to_string(&mut data)?;
    data = data.trim().to_string();
    let data_vec: Vec<char> = data.chars().collect();

    let mut list: Rc<RefCell<ListNode>> = Rc::new(RefCell::new(ListNode {
        value: "r".to_string(),
        next: None,
    }));

    let first = list.clone();

    for l in "oygbv".chars() {
        list.borrow_mut().next = Some(Rc::new(RefCell::new(ListNode {
            value: l.to_string(),
            next: None,
        })));
        let next = list.borrow().next.clone().expect("next value non existent");
        list = next;
    }

    list.borrow_mut().next = Some(first);
    let next = list.borrow().next.clone().expect("next value non existent");
    list = next;

    let mut data_ordered = String::new();
    for l in "rvbgyo".chars() {
        for c in data_vec.clone() {
            if c == l {
                data_ordered.push(l);
            }
        }
    }

    let mut cont = 0;
    for l in data_ordered.chars() {
        let mut flag = true;

        while (list.borrow().value != l.to_string()) || flag {
            cont += 1;
            let next = list.borrow().next.clone().expect("next value non existent");
            list = next;
            flag = false;
        }
    }

    println!("La distancia final es: {cont}");

    Ok(())
}
