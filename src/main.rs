use std::io;
fn buy(mut usd:i32,mut btc:i32)->(i32,i32){
    let mut amt = String::from("");
    println!("How many bitcoins do you want to buy : ");
    io::stdin().read_line(&mut amt);
    let amt:i32 = amt.trim().parse().expect("Not an Integer!!");
    if amt*200 <= usd{
        usd -= amt*200;
        btc += amt;
        println!("You bought {} Bitcoin for {} USD.", amt, amt*200);
        println!("Remaining Balance: {} USD, {} BTC", usd, btc);
    }
    else{
        println!("Insufficient funds!");
    }
    return (usd, btc);
}

fn sell(mut usd:i32, mut btc:i32)->(i32,i32){
    let mut amt = String::from("");
    println!("How many bitcoins do you want to sell : ");
    io::stdin().read_line(&mut amt);
    let amt:i32 = amt.trim().parse().expect("Not an Integer!!");
    if amt <= btc{
        usd += amt*200;
        btc -= amt;
        println!("You sold {} Bitcoin for {} USD.", amt, amt*200);
        println!("Remaining Balance: {} USD, {} BTC", usd, btc);
    }
    else{
        println!("Insufficient Bitcoin!");
    }
    return (usd, btc);
}

fn console(){
    let mut usd = 1000;
    let mut btc = 0;
    let btc_price = 200;
    let mut choice = String::new();
    println!("Welcome to Rusty Crypto ATM!");
    println!("Your Balance : {} USD, {} BTC", usd, btc);
    println!("");
    println!("Choose an action:");
    println!("(b) Buy Bitcoin");
    println!("(s) Sell Bitcoin");
    println!("(c) Check Balance");
    println!("(e) Exit");
    loop{
        choice.clear();
        io::stdin().read_line(&mut choice).expect("Wrong Input!");
        let choice = choice.trim().to_string();
        if choice.eq("b"){
            (usd,btc) = buy(usd, btc);
        }
        else if choice.eq("s"){
            (usd,btc) = sell(usd, btc);
        }
        else if choice.eq("c"){
            println!("Your Balance : {} USD, {} BTC", usd, btc);
        }
        else if choice.eq("e"){
            println!("Exiting program!");
            std::process::exit(0);
        }
        else{
            
            println!("Invalid Input!");
        }
    }
}

fn main() {
    console()
}
