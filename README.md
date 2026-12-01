# kharcha

simple expense tracker in rust. runs in terminal.

made this while learning rust bcz i wanted to make smthng actually useful insted of only hello world n calculator programs. i use it to track my daily kharcha (tea, auto, bills etc).

## wat it does

- add expense (date, amount, category, note)
- show all expenses with total
- total by category (sorted, biggest first)
- delete an entry
- show ur biggest expense
- saves evrything in `kharcha.txt` so data is not lost after closing

categories r fixed -> food, travel, bills, shopping, other. if u type anything else it goes to other.

## how to run

u need rust installed first (https://rustup.rs)

```
cargo run
```

to run tests

```
cargo test
```

## sample

```
===== KHARCHA TRACKER =====
(track ur daily expenses, data is saved in kharcha.txt)
loaded 0 old entries

1. add expense
2. show all
3. total by category
4. delete one
5. biggest expense
6. save n exit
enter choice: 2
------------------------------
1. 01-12-2026 | Rs 120.00 | food | tea, samosa
2. 01-12-2026 | Rs 450.00 | travel | auto to office
3. 02-12-2026 | Rs 1299.00 | bills | wifi
------------------------------
TOTAL = Rs 1869.00

enter choice: 3
category wise:
  bills      Rs 1299.00
  travel     Rs 450.00
  food       Rs 120.00
```

## files

- `src/main.rs` - menu loop n all the options
- `src/expense.rs` - Expense struct n Category enum
- `src/storage.rs` - save / load from file

## things i learnt

- String vs &str was very confusing in start. still not 100% clear tbh
- cant do `match` on String directly, need `.as_str()`
- f64 cant use `.max()` bcz it dosent have Ord (NaN problem), so wrote loop manually
- HashMap order is random evry time, had to sort it
- `?` operator is v useful for file errors
- need to `flush()` stdout otherwise print! msg dosent show b4 input

## todo

- [ ] proper date check (rn it takes anything)
- [ ] monthly report
- [ ] edit an entry
- [ ] maybe use csv / serde crate later
