fn main() {
    let mut content = 0;
    let _result = loop {
        content += 1; 
        if content == 10 {
            break content * 2;
        };
        println!("this is the loop: {content }")
    };

    // loop labels 

    let mut count = 0;
    'counting_up: loop { 
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }

    // while loop

    let number = 3;
    while number != 0 {
        println!("{number}!");
        break;
    }
    println!("LIFTOFF!!!");


    // for loop

    let a = [1,2,3,4,5,6,7,8,9];
    let b = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];

    for element in a {
        println!("this is the element for the {element} array")
    } for letter in b {
        println!("this is the letter for the {letter} array")
    }
}

