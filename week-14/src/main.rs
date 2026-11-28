use std::io::Read;

fn main() {
    // Change this variable to test different roles:
    // "Administrator", "Project manager", "Employee", "Customer", or "Vendor"
    let role = "Employee"; 

    println!("Accessing database structure as: {}\n", role);

    match role {
        "Administrator" => {
            let mut file = std::fs::File::open("globacom_db.sql").unwrap();
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();
            print!("{}", contents);
        }
        "Project manager" => {
            let mut file = std::fs::File::open("project_tb.sql").unwrap();
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();
            print!("{}", contents);
        }
        "Employee" => {
            let mut file = std::fs::File::open("staff_tb.sql").unwrap();
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();
            print!("{}", contents);
        }
        "Customer" => {
            let mut file = std::fs::File::open("customer_tb.sql").unwrap();
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();
            print!("{}", contents);
        }
        "Vendor" => {
            let mut file = std::fs::File::open("dataplan_tb.sql").unwrap();
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();
            print!("{}", contents);
        }
        _ => {
            println!("Unauthorized role.");
        }
    }
}