use anyhow::Result;
use indoc::indoc;
use std::io::{self, Write};

fn main() -> Result<()> {
    print!(indoc!(
        "
        *----- Calculator -----*

         1) Add 
         2) Sub
         3) Mul 
         4) Div

        "
    ));

    let mut operator: Option<Operator> = None;
    let mut temp = String::new();
    let (mut v1, mut v2): (f64, f64);

    'outer: loop {
        temp.clear();
        print!("Choose an operator: ");
        io::stdout().flush()?;
        io::stdin().read_line(&mut temp)?;

        if let Ok(operator_val) = temp.trim().parse::<u8>() {
            match operator_val {
                1 => operator = Some(Operator::Add),
                2 => operator = Some(Operator::Sub),
                3 => operator = Some(Operator::Mul),
                4 => operator = Some(Operator::Div),
                _ => {
                    println!("Choose a valid operator (1/2/3/4)");
                    continue;
                }
            }
        }

        temp.clear();

        v1 = {
            print!("Enter the first value: ");
            io::stdout().flush()?;
            io::stdin().read_line(&mut temp)?;
            temp.trim().parse()?
        };

        temp.clear();

        v2 = {
            print!("Enter the second value: ");
            io::stdout().flush()?;
            io::stdin().read_line(&mut temp)?;
            temp.trim().parse()?
        };

        temp.clear();

        if let Some(operator) = operator.take() {
            match operator {
                Operator::Add => add(v1, v2),
                Operator::Sub => sub(v1, v2),
                Operator::Mul => mul(v1, v2),
                Operator::Div => div(v1, v2),
            }
        }

        'inner: loop {
            print!("Continue (Y/N)? ");
            io::stdout().flush()?;
            io::stdin().read_line(&mut temp)?;

            if let Some(decider) = temp.trim().chars().next() {
                if matches!(decider, 'Y' | 'y') {
                    break 'inner;
                } else if matches!(decider, 'N' | 'n') {
                    break 'outer;
                } else {
                    temp.clear();
                    continue 'inner;
                }
            }
        }
    }

    Ok(())
}

enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

fn add(v1: f64, v2: f64) {
    println!("{v1} + {v2} = {}", v1 + v2);
}

fn sub(v1: f64, v2: f64) {
    println!("{v1} - {v2} = {}", v1 - v2);
}

fn mul(v1: f64, v2: f64) {
    println!("{v1} * {v2} = {}", v1 * v2);
}

fn div(v1: f64, v2: f64) {
    if v2 == 0.0 {
        println!("Division by zero is not possible");
    } else {
        println!("{v1} / {v2} = {}", v1 / v2);
    }
}
