use meetup_rs::get_events;

// fn main() {
//     let group = String::from("rust-tlv");

//     get_events(&group);
// }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<String>>();
    if args.len() != 2 {
        eprintln!("Usage: {} <meetup-group>", args[0]);
        std::process::exit(1);
    }
    let group = args[1].clone();

    get_events(&group).await?;

    Ok(())
}
