//     // enum Option<T> {
//     //     Some(T),
//     //     None,
//     // }

//     // enum Result<T, E> {
//     //     Ok(T),
//     //     Err(E),
//     // }

//     fn main () {
//         let result = divide(10.0,0.0);
//         match result {
//             Some(x) => println!("Result:{}",x),
//             None => println! ("Cannot be dividedd by zero ")
//         }
//     }


// // example of real world examples 

// fn divide (numerator: f64, denominator:f64) -> Option<f64> {
//     if denominator == 0.0 {
//         None
//     } else {
//         Some(numerator/denominator)
//     }
// }


//result <T,E>

fn divide_result(numerator:f64, denominator:f64) -> Result<f64,String> {
    if denominator == 0.0 {
        Err("Cannot divide by 0".to_string())
    } else {
        Ok(numerator/denominator)
    }
}

fn main () {
    match divide_result(100.0, 54.5) {
        Ok(result)=> println!("Result:{}", result),
        Err(err) => println!("the error is:{}", err)
    }
}