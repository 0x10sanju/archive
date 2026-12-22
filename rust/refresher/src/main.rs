use indoc::indoc;
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn main() -> anyhow::Result<ExitCode> {
    print!(indoc!(
        "
        *======================================*
        |              Calculator              |
        *======================================*
        | Methods:                             |
        |          1) +                        |
        |          2) -                        |
        |          3) *                        | 
        |          4) /                        |
        *======================================*
        "
    ));

    let mut is_first_run: bool;
    let mut operator: Option<Operator>;
    let mut temp = String::new();
    'outer: loop {
        temp.clear();
        print!("Choose an operator to perform calculation (1/2/3/4): ");
        io::stdout().flush()?;
        io::stdin().read_line(&mut temp)?;

        match temp.trim().parse::<u8>()? {
            1 => operator = Some(Operator::Add),
            2 => operator = Some(Operator::Sub),
            3 => operator = Some(Operator::Mul),
            4 => operator = Some(Operator::Div),
            _ => {
                println!("Invalid operator");
                continue;
            }
        }

        temp.clear();

        if let Some(operator) = operator {
            match operator {
                Operator::Add => add()?,
                Operator::Sub => sub()?,
                Operator::Mul => mul()?,
                Operator::Div => div()?,
            }
        }

        is_first_run = false;
        if !is_first_run {
            'inner: loop {
                print!("Continue (Y/N)? ");
                io::stdout().flush()?;
                io::stdin().read_line(&mut temp)?;
                if let Some(temp) = temp.trim().chars().next() {
                    if matches!(temp, 'N' | 'n') {
                        println!("Bye from calculator!");
                        return Ok(ExitCode::SUCCESS);
                    } else if matches!(temp, 'Y' | 'y') {
                        continue 'outer;
                    } else {
                        println!("Enter a valid value (Y/N)");
                        continue 'inner;
                    }
                }
            }
        }
    }
}

enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

fn add() -> anyhow::Result<()> {
    let (mut v1, mut v2) = (String::new(), String::new());

    print!("Enter the first value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v1)?;

    print!("Enter the second value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v2)?;

    let (v1, v2) = (v1.trim().parse::<f64>()?, v2.trim().parse::<f64>()?);

    println!("{v1} + {v2} = {}", v1 + v2);

    Ok(())
}

fn sub() -> anyhow::Result<()> {
    let (mut v1, mut v2) = (String::new(), String::new());

    print!("Enter the first value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v1)?;

    print!("Enter the second value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v2)?;

    let (v1, v2) = (v1.trim().parse::<f64>()?, v2.trim().parse::<f64>()?);

    println!("{v1} - {v2} = {}", v1 - v2);

    Ok(())
}

fn mul() -> anyhow::Result<()> {
    let (mut v1, mut v2) = (String::new(), String::new());

    print!("Enter the first value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v1)?;

    print!("Enter the second value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v2)?;

    let (v1, v2) = (v1.trim().parse::<f64>()?, v2.trim().parse::<f64>()?);

    println!("{v1} * {v2} = {}", v1 * v2);

    Ok(())
}

fn div() -> anyhow::Result<()> {
    let (mut v1, mut v2) = (String::new(), String::new());

    print!("Enter the first value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v1)?;

    print!("Enter the second value: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut v2)?;

    let (v1, v2) = (v1.trim().parse::<f64>()?, v2.trim().parse::<f64>()?);

    if v2 == 0.0 {
        println!("Cant divide by 0");
    } else {
        println!("{v1} / {v2} = {}", v1 / v2);
    }

    Ok(())
}
