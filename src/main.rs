use std::env;
fn main(){

    let args:Vec<String> =  env::args().collect();

    if args.len() !=4 {
        eprintln!("Usage : Calculator <first number> <operator> <second number>");
        eprintln!("Example : cargo run 10 + 5");

        std::process::exit(1);
    }

    let frst_num : f64 = args[1].parse().expect("Error : First number isnt valid");
    let operator : &str = &args[2];
    let scnd_num : f64 = args[3].parse().expect("Error : Second number is not valid");

    let res = match operator {
        "+" => frst_num + scnd_num,
        "-" => frst_num - scnd_num,
        "*" => frst_num * scnd_num,
        "/" => {
            if scnd_num == 0.0 {
                eprint!("Error : cant divide with zero");
                std::process::exit(1);
            }
            frst_num/scnd_num
        }

        _ =>{
            eprint!("Error : Invalid operator");
            std::process::exit(1);
        }
    };

    println!("{} {} {} = {},",frst_num,operator,scnd_num,res)

}