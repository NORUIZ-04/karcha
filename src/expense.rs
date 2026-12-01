// enum for category bcz category can be only these few things
#[derive(Debug, Clone, PartialEq)]
pub enum Category {
    Food,
    Travel,
    Bills,
    Shopping,
    Other,
}

impl Category {
    // user types text, we convert to enum here
    pub fn from_text(text: &str) -> Category {
        match text.trim().to_lowercase().as_str() {
            "food" => Category::Food,
            "travel" => Category::Travel,
            "bills" => Category::Bills,
            "shopping" => Category::Shopping,
            _ => Category::Other, // anything else goes to other
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Category::Food => "food",
            Category::Travel => "travel",
            Category::Bills => "bills",
            Category::Shopping => "shopping",
            Category::Other => "other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Expense {
    pub date: String,
    pub amount: f64,
    pub category: Category,
    pub note: String,
}

impl Expense {
    pub fn new(date: String, amount: f64, category: Category, note: String) -> Expense {
        Expense {
            date,
            amount,
            category,
            note,
        }
    }

    pub fn to_display(&self) -> String {
        if self.note.is_empty() {
            format!("{} | Rs {:.2} | {}", self.date, self.amount, self.category.name())
        } else {
            format!(
                "{} | Rs {:.2} | {} | {}",
                self.date,
                self.amount,
                self.category.name(),
                self.note
            )
        }
    }

    // for saving in file. format is -> date,amount,category,note
    pub fn to_line(&self) -> String {
        format!(
            "{},{},{},{}",
            self.date,
            self.amount,
            self.category.name(),
            self.note
        )
    }

    // reverse of to_line. returns None if line is broken
    pub fn from_line(line: &str) -> Option<Expense> {
        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() < 3 {
            return None;
        }

        let amount: f64 = match parts[1].trim().parse() {
            Ok(a) => a,
            Err(_) => return None,
        };

        // note can have comma inside also (like "tea, samosa")
        // so join all remaining parts back
        let mut note = String::new();
        if parts.len() > 3 {
            note = parts[3..].join(",");
        }

        Some(Expense::new(
            parts[0].to_string(),
            amount,
            Category::from_text(parts[2]),
            note,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_from_text() {
        assert_eq!(Category::from_text("Food"), Category::Food);
        assert_eq!(Category::from_text("  TRAVEL "), Category::Travel);
        assert_eq!(Category::from_text("movie"), Category::Other);
    }

    #[test]
    fn test_line_save_and_load() {
        let e = Expense::new(
            "01-12-2026".to_string(),
            120.5,
            Category::Food,
            "tea, samosa".to_string(),
        );
        let line = e.to_line();
        let back = Expense::from_line(&line).unwrap();

        assert_eq!(back.date, "01-12-2026");
        assert_eq!(back.amount, 120.5);
        assert_eq!(back.category, Category::Food);
        assert_eq!(back.note, "tea, samosa"); // comma inside note shud stay
    }

    #[test]
    fn test_bad_line() {
        assert!(Expense::from_line("hello").is_none());
        assert!(Expense::from_line("01-12-2026,abc,food").is_none());
    }
}
