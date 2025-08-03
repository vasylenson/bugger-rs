use bugger::{Account, Category, Month, Transaction};

fn main() {
    let mut account = Account::new();
    let food = Category { name: "food" };
    let salary = Category { name: "salary" };

    let june = Month {
        month: 6,
        year: 2025,
    };
    let july = Month {
        month: 7,
        year: 2025,
    };

    account.add_transaction(Transaction {
        amount: -100,
        category: &food,
        month: &june,
    });
    account.add_transaction(Transaction {
        amount: 1000,
        category: &salary,
        month: &june,
    });
    account.add_transaction(Transaction {
        amount: -400,
        category: &food,
        month: &july,
    });
    account.add_transaction(Transaction {
        amount: 1000,
        category: &salary,
        month: &july,
    });

    dbg!(account.balance());
    print_account(&account);
}

fn print_account(account: &Account) {
    let header = account
        .all_categories()
        .iter()
        .map(|&c| c.name)
        .collect::<Vec<&str>>()
        .join(" | ");

    println!("{}\n{}", header, "-".repeat(header.len()));
}
