use crate::expense::Expense;
use std::fs;
use std::fs::File;
use std::io::Write;

// reads the file and makes list of expenses
pub fn load(file_name: &str) -> Vec<Expense> {
    let mut list = Vec::new();

    // first time file wont be there, so just return empty list
    let content = match fs::read_to_string(file_name) {
        Ok(c) => c,
        Err(_) => return list,
    };

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match Expense::from_line(line) {
            Some(e) => list.push(e),
            None => println!("skipping bad line in file: {}", line),
        }
    }

    list
}

// writes full list again (overwrites old file)
pub fn save(file_name: &str, expenses: &Vec<Expense>) -> std::io::Result<()> {
    let mut file = File::create(file_name)?;
    for e in expenses {
        writeln!(file, "{}", e.to_line())?;
    }
    Ok(())
}
