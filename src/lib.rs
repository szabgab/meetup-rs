pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub async fn get_events(group: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("https://www.meetup.com/{group}/events/");
    //dbg!(&url);
    let resp = reqwest::get(url).await?;
    // .json::<HashMap<String, String>>()
    // .await?;
    //    println!("{:#?}", resp);
    if resp.status().is_success() {
        println!("{}", resp.text().await?);
    } else {
        println!("Error: {}", resp.status());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
