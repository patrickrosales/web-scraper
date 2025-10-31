use reqwest::Client;
use scraper::{Html, Selector};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <url>", args[0]);
        std::process::exit(1);
    }

    let url = &args[1];
    let client = Client::new();
    let response = client.get(url).send().await?;
    let html = response.text().await?;
    let document = Html::parse_document(&html);

    let link_selector = Selector::parse("a").expect("Invalid selector");

    println!("Links found:");
    for element in document.select(&link_selector) {
        if let Some(href) = element.value().attr("href") {
            println!("  {}", href);
        }
    }

    Ok(())
}
