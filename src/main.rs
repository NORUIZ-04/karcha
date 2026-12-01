mod expense;
mod storage;

use expense::{Category, Expense};
use std::collections::HashMap;
use std::io;
use std::io::Write;

const FILE_NAME: &str = "kharcha.txt";

fn main() {
    println!("===== KHARCHA TRACKER =====");
    println!("(track ur daily expenses, data is saved in {})", FILE_NAME);

    // load old data first if file is there
    let mut expenses: Vec<Expense> = storage::load(FILE_NAME);
    println!("loaded {} old entries", expenses.len());

    loop {
        println!();
        println!("1. add expense");
        println!("2. show all");
        println!("3. total by category");
        println!("4. delete one");
        println!("5. biggest expense");
        println!("6. save n exit");

        let choice = read_input("enter choice: ");

        // .as_str() bcz cant match String directly with "1"
        match choice.as_str() {
            "1" => add_expense(&mut expenses),
            "2" => show_all(&expenses),
            "3" => show_totals(&expenses),
            "4" => delete_expense(&mut expenses),
            "5" => biggest(&expenses),
            "6" => {
                match storage::save(FILE_NAME, &expenses) {
                    Ok(_) => println!("saved {} entries. bye!!", expenses.len()),
                    Err(e) => println!("could not save :( error - {}", e),
                }
                break;
            }
            _ => println!("wrong choice, pls enter 1 to 6"),
        }
    }
}

// small helper fn bcz i was writing same lines again n again
fn read_input(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap(); // w/o this msg was not showing b4 typing

    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input).unwrap();

    // if input is closed (ctrl+z / ctrl+d) it was looping forever
    // so treating it as exit
    if bytes == 0 {
        return String::from("6");
    }

    input.trim().to_string()
}

fn add_expense(expenses: &mut Vec<Expense>) {
    // TODO: check date format properly, rn it takes anything
    let date = read_input("date (dd-mm-yyyy): ");

    let amount_str = read_input("amount (Rs): ");
    let amount: f64 = match amount_str.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("thats not a valid amount, try again");
            return;
        }
    };

    if amount <= 0.0 {
        println!("amount shud be more than 0");
        return;
    }

    println!("categories -> food, travel, bills, shopping, other");
    let cat_str = read_input("category: ");
    let category = Category::from_text(&cat_str);

    let note = read_input("note (optional, just press enter to skip): ");

    let exp = Expense::new(date, amount, category, note);
    println!("added -> {}", exp.to_display());
    expenses.push(exp);
}

fn show_all(expenses: &Vec<Expense>) {
    if expenses.is_empty() {
        println!("no expenses yet");
        return;
    }

    let mut total = 0.0;
    println!("------------------------------");
    for (i, e) in expenses.iter().enumerate() {
        println!("{}. {}", i + 1, e.to_display());
        total += e.amount;
    }
    println!("------------------------------");
    println!("TOTAL = Rs {:.2}", total);
}

fn show_totals(expenses: &Vec<Expense>) {
    if expenses.is_empty() {
        println!("nothing to show");
        return;
    }

    let mut totals: HashMap<String, f64> = HashMap::new();
    for e in expenses {
        let key = e.category.name().to_string();
        *totals.entry(key).or_insert(0.0) += e.amount;
    }

    // hashmap order was changing evry time i run,
    // so putting in vec and sorting by amount (big first)
    let mut list: Vec<(String, f64)> = totals.into_iter().collect();
    list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    println!("category wise:");
    for (cat, amt) in list {
        println!("  {:<10} Rs {:.2}", cat, amt);
    }
}

fn delete_expense(expenses: &mut Vec<Expense>) {
    if expenses.is_empty() {
        println!("nothing to delete");
        return;
    }

    show_all(expenses);
    let num_str = read_input("enter number to delete: ");

    let num: usize = match num_str.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("pls enter a number");
            return;
        }
    };

    // list starts from 1 for user but vec starts from 0
    if num == 0 || num > expenses.len() {
        println!("no entry with number {}", num);
        return;
    }

    let removed = expenses.remove(num - 1);
    println!("deleted -> {}", removed.to_display());
}

fn biggest(expenses: &Vec<Expense>) {
    if expenses.is_empty() {
        println!("no expenses yet");
        return;
    }

    // first i tried max() but f64 dosent have Ord, so doing manually
    let mut big = &expenses[0];
    for e in expenses {
        if e.amount > big.amount {
            big = e;
        }
    }

    println!("biggest expense -> {}", big.to_display());
}
