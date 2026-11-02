use std::{fmt::Display, io::{Read, StdinLock, Write}};

#[derive(Clone, Copy, Debug)]
#[allow(unused)] // Needed because these are only contstructed by transmute, but the compiler does not know that
enum Op {
    Add = 0,
    Subtract = 1,
    Multiply = 2,
    Divide = 3
}
impl Op {
    fn execute(self, left: i128, right: i128) -> Result<i128, MathError> {

        match self {
            Self::Divide if right == 0 => Err(MathError::DivideByZero),
            op => match op {
                Self::Add => left.checked_add(right),
                Self::Subtract => left.checked_sub(right),
                Self::Multiply => left.checked_mul(right),
                Self::Divide => left.checked_div(right)
            }.ok_or(MathError::Overflow(op))
        }
    }
}
impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Add => "add",
            Self::Subtract => "subtract",
            Self::Multiply => "multiply",
            Self::Divide => "divide"
        };

        write!(f, "{}", name)
    }
}

#[derive(Clone, Copy, Debug)]
enum MathError {
    Overflow(Op),
    DivideByZero
}
impl Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DivideByZero => write!(f, "divide by zero"),
            Self::Overflow(op) => write!(f, "{} with overflow", op)
        }
    }
}

fn main() {
    let (_, choice) = choose("What operation do you want to do?", &["Addition", "Subtraction", "Multiplication", "Division"]);

    // Safety: choice is ALWAYS in range of the enum
    let choice: Op = unsafe {
        std::mem::transmute(choice as u8)
    };

    let mut left = integer("Left number", ">");
    let mut right = integer("Right number", ">");

    {
        let left = (&raw mut left).expose_provenance();
        let right = (&raw mut right).expose_provenance();
        
        println!("\x1B[33mWARNING: It is undefined behavior to enter an invalid choice. ;>\x1B[0m");
        println!("Do you want to modify left or right?\nLeft: {}\nRight: {}\nNone: 0", left, right);
        loop {
            let choice: *mut i128 = std::ptr::with_exposed_provenance_mut(integer("Choice", ">") as usize);

            // Safety: Assume the user is competent
            if let Some(choice) = unsafe { choice.as_mut() } {
                *choice = integer("New value", ">");
                println!("Any else?");
            } else {
                break
            }
        }
    }

    match choice.execute(left, right) {
        Ok(result) => println!("Got {}", result),
        Err(error) => println!("Attempted to {}", error)
    }
}

// Zero-allocation integer reading. Because that is a thing we needed. \0/
fn integer(prompt: &str, indicator: &str) -> i128 {
    let mut stdin = std::io::stdin().lock();

    print!("{}", prompt);
    loop {
        print!("{} ", indicator);
        std::io::stdout().flush().unwrap();
    
        let number = consume_number(&mut stdin);
        match number {
            Ok(None) => println!("No input provided!"),
            Ok(Some(number)) => return number,
            Err(error) => {
                println!("{}", error);

                let mut character = 0u8;
                while !consume_line_end(character, &mut stdin) {
                    stdin.read_exact(std::slice::from_mut(&mut character)).unwrap();
                }
            }
        }
    }
}
fn consume_number(stdin: &mut StdinLock) -> Result<Option<i128>, &'static str> {
    let mut number = 0i128;

    let mut character = 0u8; // I'd love to make this MaybeUninit to, ya' know, save the single instruction used to initalize to zero, but there's no stable way to read from stdin into uninitalized memory ):
    stdin.read_exact(std::slice::from_mut(&mut character)).unwrap();

    let negative = character == 45;
    if !negative {
        if consume_line_end(character, stdin) {
            return Ok(None)
        }

        number = consume_digit(number, character)?;
    };

    loop {
        stdin.read_exact(std::slice::from_mut(&mut character)).unwrap();
        if consume_line_end(character, stdin) {
            return Ok(Some(match negative {
                true => -number,
                false => number
            }))
        }

        number = consume_digit(number, character)?;
    }


}
fn consume_digit(number: i128, character: u8) -> Result<i128, &'static str> {
    // Check for digit, also works for multibyte utf8 characters, as they won't fall in the digit range
    if character < 48 || character > 57 {
        return Err("Invalid digit")
    }

    // Safety: digit is never > 48 as that was just checked
    let digit = unsafe {
        character.unchecked_sub(48)
    };

    match number.checked_mul(10).and_then(|n| n.checked_add(digit as i128)) {
        Some(number) => return Ok(number),
        None => return Err("Overflow")
    };
}
fn consume_line_end(character: u8, stdin: &mut StdinLock) -> bool {

    // New line
    if character == 10 {
        return true
    }

    // Carriage return
    if character == 13 {
        // Must be followed by line feed
        let mut character = 0u8;
        stdin.read_exact(std::slice::from_mut(&mut character)).unwrap(); 
        if character != 10 {
            panic!("Invalid input line formatting, can't determine line edge")
        }

        return true
    };

    false
}


fn choose<'a>(prompt: &str, options: &[&'a str]) -> (&'a str, usize) {
    println!("{}", prompt);
    for (i, option) in options.iter().enumerate() {
        println!("{}. {}", i+1, option);
    }

    let mut choice = integer("", ">");

    while choice <= 0 || choice > options.len() as i128 {
        println!("Invalid choice.");
        choice = integer("", ">")
    };

    // Safety: Can't exit the while loop if choice is out of range
    // There's a better way to write this, but this isn't real code, so no :>
    unsafe {
        let choice = (choice as usize).unchecked_sub(1);
        (options.get_unchecked(choice), choice)   
    }


}