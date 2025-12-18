use std::io;
use aoc_lib::DataFile;
use std::cmp;

fn assemble(numbers: Vec<i32>, total: i64, n: i32) -> i64 {
    let nnums = numbers.len();

    let mut index = 0;
    let mut value = 0;
    let limit = nnums - (n-1) as usize;
    
    for i in 0..limit {
        if numbers[i] > value{
            index = i;
            value = numbers[i]
        }
    }

    let newval: i64 = total + (numbers[index] as i64)*10_i64.pow((n-1) as u32);
    let n_new: i32 = n-1;
    if n_new == 0{
        newval
    }else{
        assemble(numbers[index+1..].to_vec(), newval, n_new)
    }

}

fn main() -> io::Result<()> {

    let path = "input_day3.txt";
    
    let data = DataFile::from_file(path)?;


    let mut val1: i32 = 0;
    let mut val2: i64 = 0;

    for line in data.iter_lines(){
        let nums = line.chars().map(|c| c.to_digit(10).unwrap() as i32).collect::<Vec<i32>>();
        let nnums = nums.len();
        let mut maxval: i32 = 0;
        for i1 in 0..nnums-1 {
            for i2 in i1+1..nnums {
                maxval = cmp::max(maxval, 10*nums[i1] + nums[i2]);
            }
        }

        val1 += maxval;
        val2 += assemble(nums, 0 as i64, 12)
        


    }
    println!("Solution to part 1: {}", val1);
    println!("Solution to part 2: {}", val2);

    Ok(())
}