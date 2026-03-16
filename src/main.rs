fn main()
{
    // match equivalente di switch
    println!("Hello, world!");
    // stampare senza \n
    print!("no newline");
    println!("newline");

    /*
        DATA TYPES
        (rust decets types automatically)
    */
    let x = 3;
    let z : i32 = 3; // interi
    let w : f64 = 3.5; // float
    let y : bool = true;

    println!("{} {} {} {}", x, z, w, y);

    // unused variable warning: ADD UNDERSCORE
    let _x = 3;
    
    // VAR
    let var = 3;
    match var {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("other") // default case
    }

    // Enum in Uppercase
    #[allow(dead_code)] // applicato solo all'elemento successivo
    enum Days {
        Monday, // values are called "variants"
        Tuesday,
        Wednesday,
        Thursday,
        Friday,
        Saturday,
        Sunday
    }

    let day = Days::Monday;
    match day {
        Days::Monday => println!("È lunedì"),
        Days::Tuesday => println!("È martedì"),
        Days::Wednesday => println!("È mercoledì"),
        Days::Thursday => println!("È giovedì"),
        Days::Friday => println!("È venerdì"),
        Days::Saturday => println!("È sabato"),
        Days::Sunday => println!("È domenica"),
    }

    // to use a enum, create a variable and assign
    // let day = Days::Monday;       // ========== NON VA
    // println!("{}", day);

    // CONST
    // - MUST have a type
    // - uppercase by convention
    const A : i32 = 3;
    println!("{}", A);

    // CASTING
    println!("{}", w + z as f64); // casting

    // Fibonacci
    println!("{}", fibo(0));
    println!("{}", fibo(1));
    println!("{}", fibo(2));
    println!("{}", fibo(3));

    // Fibonacci funzionale
    println!("{}", tail_fibo(0, 1, 1));
    println!("{}", tail_fibo(1, 1, 1));
    println!("{}", tail_fibo(2, 1, 1));
    println!("{}", tail_fibo(3, 1, 1));
}


/*
    funzioni
    - se manca punto e virgola, ritorna il valore (IMPLICIT RETURN)
    - i tipi nelle funzioni devono essere definite
*/
fn _add(x: i32, y: i32) -> i32
{
    x + y // implicit return
}

fn _match_value(x: i32)
{
    match x {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("other") // default case
    }
}

fn fibo (n: i32) -> i32
{
    if n == 0 || n == 1
    {
        return 1;
    }
    else
    {
        return fibo(n - 1) + fibo(n - 2);
    }
}

// Versione programmazione funzionale (tail recursion)
fn tail_fibo (n: i32, prev1: i32, prev2: i32) -> i32
{
    if n == 0 || n == 1
    {
        prev2
    }
    else
    {
        tail_fibo(n - 1, prev2, prev1 + prev2)
    }
}