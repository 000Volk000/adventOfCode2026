use std::{fs::File, io::Read};

fn check_tree(data: String, line: usize, col: usize, right: bool) -> Vec<(usize, usize)> {
    let mut ret_v = Vec::<(usize, usize)>::new();
    let data_proccessed: Vec<String> = data.lines().map(|x| x.to_string()).collect::<Vec<_>>()
        [line..]
        .to_vec()
        .iter()
        .map(|x| x[col..].to_string())
        .collect();

    let sum: (usize, usize);
    let mut data_analyze = String::new();
    if right {
        data_analyze = data_proccessed[0].clone();
        sum = (0, 1);
    } else {
        for l in data_proccessed.clone() {
            data_analyze.push(l.chars().next().unwrap());
        }
        sum = (1, 0);
    }

    for char in data_analyze.chars().enumerate() {
        if char.1 == '#' {
            ret_v.push((line + sum.0 * char.0, col + sum.1 * char.0));
        }
    }

    ret_v
}

fn main() -> std::io::Result<()> {
    let mut file = File::open("data/sample.txt")?;
    let mut data = String::new();
    file.read_to_string(&mut data)?;
    data = data.trim().to_string();

    let mut cont = 0;
    for line in data.lines().enumerate() {
        for char in line.1.chars().enumerate() {
            if char.1 == '#' {
                let right = check_tree(data.clone(), line.0, char.0, true);
                let down = check_tree(data.clone(), line.0, char.0, false);
                for r in right.clone() {
                    let right_low = check_tree(data.clone(), r.0, r.1, false);
                    for d in down.clone() {
                        let down_right = check_tree(data.clone(), d.0, d.1, true);
                        for rc in right_low.clone() {
                            for cr in down_right.clone() {
                                if rc == cr {
                                    cont += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("The final cont is {cont}");
    Ok(())
}
