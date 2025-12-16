use std::io;
use aoc_lib::DataFile;

fn main() -> io::Result<()> {
    let path = "input.txt";
    
    let data = DataFile::from_file(path)?;

    let mut value: i32 = 50;
    let mut value_pt2: i32 = 50;
    let mut counter: i32 = 0;
    let mut counter_pt2: i32 = 0;

    for line in data.iter_lines() { 
        let mut chars = line.chars();
        let letter = chars.next().unwrap();
        let number: i32 = chars.collect::<String>().parse().unwrap();
        let mut change = 0;
        if letter == 'R'{
            value += number;
            change = 1;
        } else {
            value -= number;
            change = -1;
        }
        
        for i in 0..number.abs() {
            value_pt2 += change;
            value_pt2 = value_pt2 % 100;
            if value_pt2 == 0{
                counter_pt2 += 1;
            }
        }
        if value == 0 {
            counter += 1;
            
        }
    }
    println!("Answer pt1 = {}", counter);
    println!("Answer pt2 = {}", counter_pt2);

    Ok(())
}