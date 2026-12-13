
// use settrade_dw::dw28::DW28;
use reqwest::Client;

macro_rules! DW_PRICE_TABLE_URL {
    ($symbol:expr) => {
        if cfg!(not(feature = "stub-server")) {
            format ! ( "https://www.thaidw.com/api/warrants/th/livematrix/{symbol}.warrantsapi.json", symbol=$symbol )
        } else {
            format ! ( "http://localhost:54040/mock/dw28/pricetable/{symbol}", symbol=$symbol )
        }
    };
}

#[tokio::main]
async fn main() {
    let symbol = std::env::args().nth(1).expect("Please provide a DW symbol as the first argument.");

    let content = Client::new ( )
        .get (
            DW_PRICE_TABLE_URL ! ( symbol )
                .as_str ( )
        )
        .header("user-agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36 Edg/158.0.0.0")
        .send ( )
        .await
        .unwrap()
        .text ( )
        .await
        .unwrap()
        ;

    println!("{}", content)
}