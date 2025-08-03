use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Month {
    pub month: u8,
    pub year: u16,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Category {
    pub name: &'static str,
}

pub struct Transaction<'a> {
    pub amount: i32,
    pub category: &'a Category,
    pub month: &'a Month,
}

pub struct Account<'a> {
    transactions: Vec<Transaction<'a>>,
}

impl<'a> Account<'a> {
    /// make a new empty account
    pub fn new() -> Self {
        Account {
            transactions: vec![],
        }
    }

    pub fn add_transaction(&mut self, transaction: Transaction<'a>) {
        self.transactions.push(transaction);
    }

    pub fn for_month(&self, month: &Month) -> Vec<&Transaction<'a>> {
        self.transactions
            .iter()
            .filter(|&r| r.month == month)
            .collect()
    }

    pub fn all_categories(&self) -> HashSet<&Category> {
        self.transactions.iter().map(|t| t.category).collect()
    }

    pub fn balance(&self) -> i32 {
        self.transactions.iter().map(|t| t.amount).sum()
    }
}
