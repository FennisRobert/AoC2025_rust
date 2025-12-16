use std::ops::Div;
use aoc_lib::DataFile;
use std::io;


fn valid_num(num: i64) -> bool{
    let strnum: String = num.to_string();
    let mut valid: bool = false;
    let (left, right) = strnum.split_at(strnum.len()/2);
    if left==right {
        valid = true;
    };
    valid

}

fn valid_range(num1: i64, num2: i64) -> i64 {
    let mut collector: i64 = 0; 
    for num in num1..num2+1 {
        if valid_num(num){
            collector += num;
        }
    }
    collector
}

fn valid_num_2(num: i64) -> bool{
    let strnum: String = num.to_string();
    let mut valid: bool = false;
    
    for icut in 1..strnum.len()/2+1 {
        let part = &strnum[..icut];
        let nrep = strnum.len()/icut;
        let repeated = part.repeat(nrep);
        if nrep >= 2 && repeated==strnum {
            valid = true;
            break
        }
    }
    valid

}

fn valid_range_2(num1: i64, num2: i64) -> i64 {
    let mut collector: i64 = 0; 
    for num in num1..num2+1 {
        if valid_num_2(num){
            println!("{} is valid! {}", num, valid_num_2(num));
            collector += num;
        }
    }
    collector
}

fn main() -> io::Result<()> {
    let path = "input_day2.txt";
    let mut pt1_total: i64 = 0;
    let mut pt2_total: i64 = 0;
    let data: DataFile = DataFile::from_file(path)?;
    
    for section in data.lines[0].split(',') {
        let parts: Vec<&str> = section.split('-').collect();
        let num1: i64 = parts[0].parse().unwrap();
        let num2: i64 = parts[1].parse().unwrap();
        pt1_total += valid_range(num1, num2);
        pt2_total += valid_range_2(num1, num2);
        
    }
    println!("part 1: {}", pt1_total);
    println!("part 2: {}", pt2_total);

    
    Ok(())
}