
pub struct DW28;

use crate::{DEFAULT_PRICE_DIGIT, instrument::{
        dw::{
            DWInfo, DWPricePair, DWPriceTable, Error,
        }, to_int_price,
    }};

#[cfg(test)]
use env_logger;

#[cfg(not(test))]
use reqwest::Client;

#[cfg(test)]
use super::reqwest_mock::HTML_MAP;

#[cfg(test)]
use super::reqwest_mock::Client;

use ahash::AHashMap as HashMap;

use regex::{
    Regex,
    RegexBuilder,
};
            
use lazy_static::lazy_static;

lazy_static ! {
    static ref RE_DAILY_PRICE_LIST : Regex = RegexBuilder::new ( r#""(\d{4}-\d{2}-\d{2})":\[([^\]]+)"# )
        .multi_line ( true )
        .build ( )
        .expect ( "Failed to create Regex pattern of the daily price data." );
    static ref RE_DW_DATA : Regex = RegexBuilder::new ( r#""LiveMatrix"\s*:\s*\[([^\]]+)"# )
        .multi_line ( true )
        .build ( )
        .expect ( "Failed to create Regex pattern of the DW data." );
    static ref RE_DW_BID_PRICE : Regex = RegexBuilder::new ( r#""Bid"\s*:\s*"?([\d\.]+)"?"# )
        .case_insensitive ( true )
        .build ( )
        .expect ( "Failed to create Regex pattern of the DW bid price data." );
    static ref RE_UNDERLYING_BID_PRICE : Regex = RegexBuilder::new ( r#""UBid"\s*:\s*"?([\d\.]+)"?"# )
        .case_insensitive ( true )
        .build ( )
        .expect ( "Failed to create Regex pattern of the underlying bid price data." );
}

#[test]
fn test_re_dw_data() {
    let test_str = r#""LiveMatrix":[{"Bid":0.69,"Ask":0.7,"UBid":90680,"UAsk":90680},{"Bid":0.68,"Ask":0.69,"UBid":90630,"UAsk":90630},{"Bid":0.67,"Ask":0.68,"UBid":90590,"UAsk":90590}]"#;
    let mut captures = RE_DW_DATA.captures_iter(test_str);
    let res = captures.next();
    assert!(res.is_some());
    let res = res.unwrap();
    let res = res.get(1);
    assert!(res.is_some());
    let res = res.unwrap().as_str();
    assert_eq!(res, r#"{"Bid":0.69,"Ask":0.7,"UBid":90680,"UAsk":90680},{"Bid":0.68,"Ask":0.69,"UBid":90630,"UAsk":90630},{"Bid":0.67,"Ask":0.68,"UBid":90590,"UAsk":90590}"#);

    let test_str = r#""123"LiveMatrix":[asd]"#;
    let mut captures = RE_DW_DATA.captures_iter(test_str);
    let res = captures.next();
    assert!(res.is_some());
    let res = res.unwrap();
    let res = res.get(1);
    assert!(res.is_some());
    let res = res.unwrap().as_str();
    assert_eq!(res, r#"asd"#);

    let test_str = r#""LiveMatrix" :    [asd]"#;
    let mut captures = RE_DW_DATA.captures_iter(test_str);
    let res = captures.next();
    assert!(res.is_some());
    let res = res.unwrap();
    let res = res.get(1);
    assert!(res.is_some());
    let res = res.unwrap().as_str();
    assert_eq!(res, r#"asd"#);
}

// unused
// macro_rules! DW_LIST_URL {
//     () => {
//         if cfg!(not(feature = "stub-server")) {
//             "https://www.thaidw.com/api/warrants/th/warrants.warrantsapi.json"
//         } else {
//             "http://localhost:54040/mock/dw28/api/warrants/th/warrants.warrantsapi.json"
//         }
//     };
// }

macro_rules! DW_PRICE_TABLE_URL {
    ($symbol:expr) => {
        if cfg!(not(feature = "stub-server")) {
            format ! ( "https://www.thaidw.com/api/warrants/th/livematrix/{symbol}.warrantsapi.json", symbol=$symbol )
        } else {
            format ! ( "http://localhost:54040/mock/dw28/pricetable/{symbol}", symbol=$symbol )
        }
    };
}

#[cfg(test)]
macro_rules! target_html_hsi_call_url {
    () => {
        DW_PRICE_TABLE_URL ! ( "HSI28C2701B" )
    };
}

#[cfg(test)]
macro_rules! target_json_hsi_call {
    () => {
        std::fs::read_to_string( "tests/dw28/dw28_HSI28C2701B_20261211.json" )
            .expect ( "Failed to open file [dw28_HSI28C2701B_20261211.json]" )
    };
}

#[cfg(test)]
macro_rules! target_html_hsi_put_url {
    () => {
        DW_PRICE_TABLE_URL ! ( "HSI28P2701A" )
    };
}

#[cfg(test)]
macro_rules! target_json_hsi_put {
    () => {
        std::fs::read_to_string( "tests/dw28/dw28_HSI28P2701A_20261213.json" )
            .expect ( "Failed to open file [dw28_HSI28P2701A_20261213.json]" )
    };
}

#[cfg(test)]
macro_rules! target_html_baba_call_url {
    () => {
        DW_PRICE_TABLE_URL ! ( "BABA28C2703A" )
    };
}

#[cfg(test)]
macro_rules! target_json_baba_call {
    () => {
        std::fs::read_to_string( "tests/dw28/dw28_BABA28C2703A_20261211.json" )
            .expect ( "Failed to open file [dw28_BABA28C2703A_20261211.json]" )
    };
}

impl DW28 {
    /// Converts the underlying-DW price pairs into a list of underlying-DW prices based on the unique DW price.
    pub fn into_dw_based<T, U: PartialEq> ( pairs: impl std::iter::Iterator<Item = (T, U)> ) -> Vec<(T, U)> {
        let list = pairs.fold(vec![], |mut acct, (u, d)| {
            if let Some((_u1, d1)) = acct.last() {
                if *d1 != d {
                    acct.push((u, d));
                }
            } else {
                acct.push((u, d));
            }

            acct
        });

        list
    }
}

#[test]
fn test_into_dw_based() {
    let pairs = vec![
        (1, 0.1),
        (2, 0.1),
        (3, 0.2),
        (4, 0.2),
        (5, 0.3),
        (6, 0.3),
        (7, 0.4),
    ];

    let result = DW28::into_dw_based(pairs.into_iter());

    assert_eq!(result[0], (1, 0.1));
    assert_eq!(result, vec![(1, 0.1), (3, 0.2), (5, 0.3), (7, 0.4)]);
}

impl DWPricePair for DW28 {
    type UnderlyingType = i32;
    type DWType = f32;

    /// Returns the list of underlying-DW prices.
    /// 
    /// # Arguments
    /// 
    /// * `dw_info` - Information of DW, including underlying symbol.
    async fn get_underlying_dw_price_pairs ( dw_info: &DWInfo ) -> Result<Vec<(Self::UnderlyingType, Self::DWType)>, Error> {
        let content = Client::new ( )
            .get (
                DW_PRICE_TABLE_URL ! ( dw_info.symbol )
                    .as_str ( )
            )
            .send ( )
            .await
            .map_err(|e| Error::FailedConnection { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to connect to thaidw.com to get DW data: {}", e.to_string())) })
            ?
            .text ( )
            .await
            .map_err(|e| Error::FailedConnection { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to get text data from thaidw.com: {}", e.to_string())) })
            ?
            ;

        let live_matrix = RE_DW_DATA.captures_iter ( content.as_str ( ) )
            .filter_map ( |captures| captures.get ( 1 ) )
            .next()
            .ok_or(Error::DataNotFound { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to find LiveMatrix data in DW price table:\n\n{}", content.as_str())) })
            ?
            .as_str()
            ;

        // get the underlying-DW price pairs from the live_matrix data
        let pairs = RE_UNDERLYING_BID_PRICE.captures_iter(live_matrix)
            .filter_map(|v| {
                if let Some(underlying_bid) = v.get(1) {
                    if let Ok(underlying_bid) = underlying_bid.as_str().parse::<f32>() {
                        return Some(to_int_price(underlying_bid, DEFAULT_PRICE_DIGIT));
                    }
                }
                None
            })
            .zip(RE_DW_BID_PRICE.captures_iter(live_matrix)
                .filter_map(|v| {
                    if let Some(dw_bid) = v.get(1) {
                        if let Ok(dw_bid) = dw_bid.as_str().parse::<f32>() {
                            return Some(dw_bid);
                        }
                    }
                    None
                })
            )
            .collect::<Vec<_>>();

        Ok(pairs)
    }
}

impl DWPriceTable for DW28 {
    type UnderlyingType = i32;
    type DWType = f32;

    // outdated
    async fn get_underlying_dw_price_table ( dw_info: &DWInfo ) -> Result<HashMap<Self::UnderlyingType, Vec<Self::DWType>>, Error> {
        #[cfg(test)]
        {
            let mut states = TEST_STATE
                .lock()
                .unwrap();

            match states.get_mut(&thread::current().id()) {
                None => {
                    states
                        .insert(
                            thread::current().id(),
                            TestState {
                                count: 1,
                                last_dw_symbol: dw_info.symbol.clone().to_string(),
                            }
                        );
                },
                Some(s) => {
                    s.count += 1;
                    s.last_dw_symbol = dw_info.symbol.clone().to_string();
                }
            }
        }

        let content = Client::new ( )
            .get (
                DW_PRICE_TABLE_URL ! ( dw_info.symbol )
                    .as_str ( )
            )
            .header("user-agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36 Edg/158.0.0.0")
            .send ( )
            .await
            .map_err(|e| Error::FailedConnection { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to connect to thaidw.com to get DW data: {}", e.to_string())) })
            ?
            ;

        let content = content
            .text ( )
            .await
            .map_err(|e| Error::FailedConnection { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to get text data from thaidw.com: {}", e.to_string())) })
            ?
            ;

        let live_matrix = RE_DW_DATA.captures_iter ( content.as_str ( ) )
            .filter_map ( |captures| captures.get ( 1 ) )
            .next()
            .ok_or(Error::DataNotFound { symbol: dw_info.symbol.clone(), info: Some(format!("Failed to find LiveMatrix data in DW price table:\n\n{}", content.as_str())) })
            ?
            .as_str()
            ;

        // get the underlying-DW price pairs from the live_matrix data
        let pairs = RE_UNDERLYING_BID_PRICE.captures_iter(live_matrix)
            .filter_map(|v| {
                if let Some(underlying_bid) = v.get(1) {
                    if let Ok(underlying_bid) = underlying_bid.as_str().parse::<f32>() {
                        return Some(to_int_price(underlying_bid, DEFAULT_PRICE_DIGIT));
                    }
                }
                None
            })
            .zip(
                RE_DW_BID_PRICE.captures_iter(live_matrix)
                .filter_map(|v| {
                    if let Some(dw_bid) = v.get(1) {
                        if let Ok(dw_bid) = dw_bid.as_str().parse::<f32>() {
                            return Some(dw_bid);
                        }
                    }
                    None
                })
            )
            .fold(HashMap::new(), |mut acc, (underlying_bid, dw_bid)| {
                acc.insert(underlying_bid, vec![dw_bid]);
                acc
            })
            ;

        Ok(pairs)
    }
}

#[cfg(test)]
use crate::testing::{gen_mock};
#[cfg(test)]
gen_mock!(dw28);
#[cfg(test)]
pub mod dw28_tests {
    use super::*;
    use super::DW28;

    use std::sync::Once;
    
    pub static BEFORE_ALL: Once = Once::new ( );

    pub fn setup ( ) {
        if ! BEFORE_ALL.is_completed() {
            BEFORE_ALL.call_once( || {
                let _ = env_logger::try_init ( );
            } );
        }
        // HTML_MAP.with ( |html_map| {
        //     let mut result = html_map.borrow_mut ( );
        //     result.insert ( DW_LIST_URL!().to_string ( ).into_boxed_str(), target_list_html!().to_string ( ) );
        // } );
    }

    macro_rules! cmp_table {
        ($table:expr, $d:expr, $u:expr) => {
            assert ! ( $table.contains_key ( &$u ) ); assert ! ( $table.get ( &$u ) == Some ( & vec ! [ $d ] ), "Failed to find underlying-DW price pair: underlying={}, DW={:?}", $u, $table.get ( &$u ) );
        };
    }

    macro_rules! cmp_pairs {
        ($vec:expr, $d:expr, $u:expr) => {
            assert ! ( $vec.contains ( & ( $u, $d ) ), "Failed to find underlying-DW price pair: underlying={}, DW={}", $u, $d );
        };
    }
    
    #[tokio::test]
    pub async fn test_get_underlying_dw_price_table_hsi_call ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_hsi_call_url!().into_boxed_str ( ), target_json_hsi_call!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_table(& DWInfo::from_str ( "HSI28C2701B" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price table: {:?}", out.err() );
        
        let table = out.unwrap ( );
        
        // check details
        assert_eq ! ( table.keys ( ).len ( ), 82 );

        cmp_table!(table, 0.45, 2344300);
        cmp_table!(table, 0.45, 2341400);
        cmp_table!(table, 0.44, 2341300);
        cmp_table!(table, 0.44, 2338500);
        cmp_table!(table, 0.43, 2338400);
        cmp_table!(table, 0.43, 2335400);
        cmp_table!(table, 0.42, 2335300);
        cmp_table!(table, 0.42, 2332400);
        cmp_table!(table, 0.41, 2332300);
        cmp_table!(table, 0.41000000000000003, 2329200);
        cmp_table!(table, 0.4, 2329100);
        cmp_table!(table, 0.4, 2326000);
        cmp_table!(table, 0.39, 2325900);
        cmp_table!(table, 0.39, 2322800);
        cmp_table!(table, 0.38, 2322700);
        cmp_table!(table, 0.38, 2319500);
        cmp_table!(table, 0.37, 2319400);
        cmp_table!(table, 0.37, 2316100);
        cmp_table!(table, 0.36, 2316000);
        cmp_table!(table, 0.36, 2312600);
        cmp_table!(table, 0.35, 2312500);
        cmp_table!(table, 0.35000000000000003, 2309100);
        cmp_table!(table, 0.34, 2309000);
        cmp_table!(table, 0.34, 2305500);
        cmp_table!(table, 0.33, 2305400);
        cmp_table!(table, 0.33, 2301800);
        cmp_table!(table, 0.32, 2301700);
        cmp_table!(table, 0.32, 2298000);
        cmp_table!(table, 0.31, 2297900);
        cmp_table!(table, 0.31, 2294100);
        cmp_table!(table, 0.3, 2294000);
        cmp_table!(table, 0.3, 2290200);
        cmp_table!(table, 0.29, 2290100);
        cmp_table!(table, 0.29000000000000004, 2286100);
        cmp_table!(table, 0.28, 2286000);
        cmp_table!(table, 0.28, 2281900);
        cmp_table!(table, 0.27, 2281800);
        cmp_table!(table, 0.27, 2277600);
        cmp_table!(table, 0.26, 2277500);
        cmp_table!(table, 0.26, 2273200);
        cmp_table!(table, 0.25, 2273100);
        cmp_table!(table, 0.25, 2268600);
        cmp_table!(table, 0.24, 2268500);
        cmp_table!(table, 0.24000000000000002, 2263900);
        cmp_table!(table, 0.23, 2263800);
        cmp_table!(table, 0.23, 2259000);
        cmp_table!(table, 0.22, 2258900);
        cmp_table!(table, 0.22, 2254000);
        cmp_table!(table, 0.21, 2253900);
        cmp_table!(table, 0.21000000000000002, 2248700);
        cmp_table!(table, 0.2, 2248600);
        cmp_table!(table, 0.2, 2243300);
        cmp_table!(table, 0.19, 2243200);
        cmp_table!(table, 0.19, 2237600);
        cmp_table!(table, 0.18, 2237500);
        cmp_table!(table, 0.18000000000000002, 2231700);
        cmp_table!(table, 0.17, 2231600);
        cmp_table!(table, 0.17, 2225600);
        cmp_table!(table, 0.16, 2225500);
        cmp_table!(table, 0.16, 2219100);
        cmp_table!(table, 0.15, 2219000);
        cmp_table!(table, 0.15000000000000002, 2212200);
        cmp_table!(table, 0.14, 2212100);
        cmp_table!(table, 0.14, 2205000);
        cmp_table!(table, 0.13, 2204900);
        cmp_table!(table, 0.13, 2197400);
        cmp_table!(table, 0.12, 2197300);
        cmp_table!(table, 0.12, 2189200);
        cmp_table!(table, 0.11, 2189100);
        cmp_table!(table, 0.11, 2180400);
        cmp_table!(table, 0.1, 2180300);
        cmp_table!(table, 0.09999999999999999, 2170900);
        cmp_table!(table, 0.09, 2170800);
        cmp_table!(table, 0.09, 2160600);
        cmp_table!(table, 0.08, 2160500);
        cmp_table!(table, 0.08, 2149200);
        cmp_table!(table, 0.07, 2149100);
        cmp_table!(table, 0.06999999999999999, 2136400);
        cmp_table!(table, 0.06, 2136300);
        cmp_table!(table, 0.060000000000000005, 2122000);
        cmp_table!(table, 0.05, 2121900);
        cmp_table!(table, 0.05, 2105100);
    }
    
    #[tokio::test]
    pub async fn test_get_underlying_dw_price_pairs_hsi_call ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_hsi_call_url!().into_boxed_str ( ), target_json_hsi_call!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_pairs(& DWInfo::from_str ( "HSI28C2701B" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price pairs: {:?}", out.err() );
        
        let pairs = out.unwrap ( );
        
        // check details
        assert_eq ! ( pairs.len ( ), 82 );

        cmp_pairs!(pairs, 0.45, 2344300);
        cmp_pairs!(pairs, 0.45, 2341400);
        cmp_pairs!(pairs, 0.44, 2341300);
        cmp_pairs!(pairs, 0.44, 2338500);
        cmp_pairs!(pairs, 0.43, 2338400);
        cmp_pairs!(pairs, 0.43, 2335400);
        cmp_pairs!(pairs, 0.42, 2335300);
        cmp_pairs!(pairs, 0.42, 2332400);
        cmp_pairs!(pairs, 0.41, 2332300);
        cmp_pairs!(pairs, 0.41000000000000003, 2329200);
        cmp_pairs!(pairs, 0.4, 2329100);
        cmp_pairs!(pairs, 0.4, 2326000);
        cmp_pairs!(pairs, 0.39, 2325900);
        cmp_pairs!(pairs, 0.39, 2322800);
        cmp_pairs!(pairs, 0.38, 2322700);
        cmp_pairs!(pairs, 0.38, 2319500);
        cmp_pairs!(pairs, 0.37, 2319400);
        cmp_pairs!(pairs, 0.37, 2316100);
        cmp_pairs!(pairs, 0.36, 2316000);
        cmp_pairs!(pairs, 0.36, 2312600);
        cmp_pairs!(pairs, 0.35, 2312500);
        cmp_pairs!(pairs, 0.35000000000000003, 2309100);
        cmp_pairs!(pairs, 0.34, 2309000);
        cmp_pairs!(pairs, 0.34, 2305500);
        cmp_pairs!(pairs, 0.33, 2305400);
        cmp_pairs!(pairs, 0.33, 2301800);
        cmp_pairs!(pairs, 0.32, 2301700);
        cmp_pairs!(pairs, 0.32, 2298000);
        cmp_pairs!(pairs, 0.31, 2297900);
        cmp_pairs!(pairs, 0.31, 2294100);
        cmp_pairs!(pairs, 0.3, 2294000);
        cmp_pairs!(pairs, 0.3, 2290200);
        cmp_pairs!(pairs, 0.29, 2290100);
        cmp_pairs!(pairs, 0.29000000000000004, 2286100);
        cmp_pairs!(pairs, 0.28, 2286000);
        cmp_pairs!(pairs, 0.28, 2281900);
        cmp_pairs!(pairs, 0.27, 2281800);
        cmp_pairs!(pairs, 0.27, 2277600);
        cmp_pairs!(pairs, 0.26, 2277500);
        cmp_pairs!(pairs, 0.26, 2273200);
        cmp_pairs!(pairs, 0.25, 2273100);
        cmp_pairs!(pairs, 0.25, 2268600);
        cmp_pairs!(pairs, 0.24, 2268500);
        cmp_pairs!(pairs, 0.24000000000000002, 2263900);
        cmp_pairs!(pairs, 0.23, 2263800);
        cmp_pairs!(pairs, 0.23, 2259000);
        cmp_pairs!(pairs, 0.22, 2258900);
        cmp_pairs!(pairs, 0.22, 2254000);
        cmp_pairs!(pairs, 0.21, 2253900);
        cmp_pairs!(pairs, 0.21000000000000002, 2248700);
        cmp_pairs!(pairs, 0.2, 2248600);
        cmp_pairs!(pairs, 0.2, 2243300);
        cmp_pairs!(pairs, 0.19, 2243200);
        cmp_pairs!(pairs, 0.19, 2237600);
        cmp_pairs!(pairs, 0.18, 2237500);
        cmp_pairs!(pairs, 0.18000000000000002, 2231700);
        cmp_pairs!(pairs, 0.17, 2231600);
        cmp_pairs!(pairs, 0.17, 2225600);
        cmp_pairs!(pairs, 0.16, 2225500);
        cmp_pairs!(pairs, 0.16, 2219100);
        cmp_pairs!(pairs, 0.15, 2219000);
        cmp_pairs!(pairs, 0.15000000000000002, 2212200);
        cmp_pairs!(pairs, 0.14, 2212100);
        cmp_pairs!(pairs, 0.14, 2205000);
        cmp_pairs!(pairs, 0.13, 2204900);
        cmp_pairs!(pairs, 0.13, 2197400);
        cmp_pairs!(pairs, 0.12, 2197300);
        cmp_pairs!(pairs, 0.12, 2189200);
        cmp_pairs!(pairs, 0.11, 2189100);
        cmp_pairs!(pairs, 0.11, 2180400);
        cmp_pairs!(pairs, 0.1, 2180300);
        cmp_pairs!(pairs, 0.09999999999999999, 2170900);
        cmp_pairs!(pairs, 0.09, 2170800);
        cmp_pairs!(pairs, 0.09, 2160600);
        cmp_pairs!(pairs, 0.08, 2160500);
        cmp_pairs!(pairs, 0.08, 2149200);
        cmp_pairs!(pairs, 0.07, 2149100);
        cmp_pairs!(pairs, 0.06999999999999999, 2136400);
        cmp_pairs!(pairs, 0.06, 2136300);
        cmp_pairs!(pairs, 0.060000000000000005, 2122000);
        cmp_pairs!(pairs, 0.05, 2121900);
        cmp_pairs!(pairs, 0.05, 2105100);


    }
    
    #[tokio::test]
    pub async fn test_get_underlying_dw_price_table_hsi_put ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_hsi_put_url!().into_boxed_str ( ), target_json_hsi_put!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_table(& DWInfo::from_str ( "HSI28P2701A" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price table: {:?}", out.err() );
        
        let table = out.unwrap ( );
        
        // check details
        assert_eq ! ( table.keys ( ).len ( ), 82 );

        cmp_table!(table, 0.18000000000000002, 2306500);
        cmp_table!(table, 0.18, 2298700);
        cmp_table!(table, 0.19, 2298600);
        cmp_table!(table, 0.19, 2291200);
        cmp_table!(table, 0.2, 2291100);
        cmp_table!(table, 0.2, 2283900);
        cmp_table!(table, 0.21000000000000002, 2283800);
        cmp_table!(table, 0.21, 2277000);
        cmp_table!(table, 0.22, 2276900);
        cmp_table!(table, 0.22, 2270400);
        cmp_table!(table, 0.23, 2270300);
        cmp_table!(table, 0.23, 2264000);
        cmp_table!(table, 0.24000000000000002, 2263900);
        cmp_table!(table, 0.24, 2257900);
        cmp_table!(table, 0.25, 2257800);
        cmp_table!(table, 0.25, 2251900);
        cmp_table!(table, 0.26, 2251800);
        cmp_table!(table, 0.26, 2246200);
        cmp_table!(table, 0.27, 2246100);
        cmp_table!(table, 0.27, 2240600);
        cmp_table!(table, 0.28, 2240500);
        cmp_table!(table, 0.28, 2235300);
        cmp_table!(table, 0.29000000000000004, 2235200);
        cmp_table!(table, 0.29, 2230000);
        cmp_table!(table, 0.3, 2229900);
        cmp_table!(table, 0.3, 2225000);
        cmp_table!(table, 0.31, 2224900);
        cmp_table!(table, 0.31, 2220000);
        cmp_table!(table, 0.32, 2219900);
        cmp_table!(table, 0.32, 2215200);
        cmp_table!(table, 0.33, 2215100);
        cmp_table!(table, 0.33, 2210600);
        cmp_table!(table, 0.34, 2210500);
        cmp_table!(table, 0.34, 2206000);
        cmp_table!(table, 0.35000000000000003, 2205900);
        cmp_table!(table, 0.35, 2201600);
        cmp_table!(table, 0.36, 2201500);
        cmp_table!(table, 0.36, 2197200);
        cmp_table!(table, 0.37, 2197100);
        cmp_table!(table, 0.37, 2193000);
        cmp_table!(table, 0.38, 2192900);
        cmp_table!(table, 0.38, 2188800);
        cmp_table!(table, 0.39, 2188700);
        cmp_table!(table, 0.39, 2184800);
        cmp_table!(table, 0.4, 2184700);
        cmp_table!(table, 0.4, 2180800);
        cmp_table!(table, 0.41000000000000003, 2180700);
        cmp_table!(table, 0.41, 2176900);
        cmp_table!(table, 0.42, 2176800);
        cmp_table!(table, 0.42, 2173100);
        cmp_table!(table, 0.43, 2173000);
        cmp_table!(table, 0.43, 2169400);
        cmp_table!(table, 0.44, 2169300);
        cmp_table!(table, 0.44, 2165700);
        cmp_table!(table, 0.45, 2165600);
        cmp_table!(table, 0.45, 2162100);
        cmp_table!(table, 0.46, 2162000);
        cmp_table!(table, 0.46, 2158600);
        cmp_table!(table, 0.47000000000000003, 2158500);
        cmp_table!(table, 0.47, 2155100);
        cmp_table!(table, 0.48, 2155000);
        cmp_table!(table, 0.48, 2151700);
        cmp_table!(table, 0.49, 2151600);
        cmp_table!(table, 0.49, 2148400);
        cmp_table!(table, 0.5, 2148300);
        cmp_table!(table, 0.5, 2145100);
        cmp_table!(table, 0.51, 2145000);
        cmp_table!(table, 0.51, 2141800);
        cmp_table!(table, 0.52, 2141700);
        cmp_table!(table, 0.52, 2138600);
        cmp_table!(table, 0.53, 2138500);
        cmp_table!(table, 0.53, 2135500);
        cmp_table!(table, 0.54, 2135400);
        cmp_table!(table, 0.54, 2132400);
        cmp_table!(table, 0.55, 2132300);
        cmp_table!(table, 0.55, 2129400);
        cmp_table!(table, 0.56, 2129300);
        cmp_table!(table, 0.56, 2126400);
        cmp_table!(table, 0.5700000000000001, 2126300);
        cmp_table!(table, 0.57, 2123400);
        cmp_table!(table, 0.58, 2123300);
        cmp_table!(table, 0.58, 2120500);
    }
    
    #[tokio::test]
    pub async fn test_get_underlying_dw_price_pairs_hsi_put ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_hsi_put_url!().into_boxed_str ( ), target_json_hsi_put!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_pairs(& DWInfo::from_str ( "HSI28P2701A" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price pairs: {:?}", out.err() );
        
        let pairs = out.unwrap ( );
        
        // check details
        assert_eq ! ( pairs.len ( ), 82 );

        cmp_pairs!(pairs, 0.18000000000000002, 2306500);
        cmp_pairs!(pairs, 0.18, 2298700);
        cmp_pairs!(pairs, 0.19, 2298600);
        cmp_pairs!(pairs, 0.19, 2291200);
        cmp_pairs!(pairs, 0.2, 2291100);
        cmp_pairs!(pairs, 0.2, 2283900);
        cmp_pairs!(pairs, 0.21000000000000002, 2283800);
        cmp_pairs!(pairs, 0.21, 2277000);
        cmp_pairs!(pairs, 0.22, 2276900);
        cmp_pairs!(pairs, 0.22, 2270400);
        cmp_pairs!(pairs, 0.23, 2270300);
        cmp_pairs!(pairs, 0.23, 2264000);
        cmp_pairs!(pairs, 0.24000000000000002, 2263900);
        cmp_pairs!(pairs, 0.24, 2257900);
        cmp_pairs!(pairs, 0.25, 2257800);
        cmp_pairs!(pairs, 0.25, 2251900);
        cmp_pairs!(pairs, 0.26, 2251800);
        cmp_pairs!(pairs, 0.26, 2246200);
        cmp_pairs!(pairs, 0.27, 2246100);
        cmp_pairs!(pairs, 0.27, 2240600);
        cmp_pairs!(pairs, 0.28, 2240500);
        cmp_pairs!(pairs, 0.28, 2235300);
        cmp_pairs!(pairs, 0.29000000000000004, 2235200);
        cmp_pairs!(pairs, 0.29, 2230000);
        cmp_pairs!(pairs, 0.3, 2229900);
        cmp_pairs!(pairs, 0.3, 2225000);
        cmp_pairs!(pairs, 0.31, 2224900);
        cmp_pairs!(pairs, 0.31, 2220000);
        cmp_pairs!(pairs, 0.32, 2219900);
        cmp_pairs!(pairs, 0.32, 2215200);
        cmp_pairs!(pairs, 0.33, 2215100);
        cmp_pairs!(pairs, 0.33, 2210600);
        cmp_pairs!(pairs, 0.34, 2210500);
        cmp_pairs!(pairs, 0.34, 2206000);
        cmp_pairs!(pairs, 0.35000000000000003, 2205900);
        cmp_pairs!(pairs, 0.35, 2201600);
        cmp_pairs!(pairs, 0.36, 2201500);
        cmp_pairs!(pairs, 0.36, 2197200);
        cmp_pairs!(pairs, 0.37, 2197100);
        cmp_pairs!(pairs, 0.37, 2193000);
        cmp_pairs!(pairs, 0.38, 2192900);
        cmp_pairs!(pairs, 0.38, 2188800);
        cmp_pairs!(pairs, 0.39, 2188700);
        cmp_pairs!(pairs, 0.39, 2184800);
        cmp_pairs!(pairs, 0.4, 2184700);
        cmp_pairs!(pairs, 0.4, 2180800);
        cmp_pairs!(pairs, 0.41000000000000003, 2180700);
        cmp_pairs!(pairs, 0.41, 2176900);
        cmp_pairs!(pairs, 0.42, 2176800);
        cmp_pairs!(pairs, 0.42, 2173100);
        cmp_pairs!(pairs, 0.43, 2173000);
        cmp_pairs!(pairs, 0.43, 2169400);
        cmp_pairs!(pairs, 0.44, 2169300);
        cmp_pairs!(pairs, 0.44, 2165700);
        cmp_pairs!(pairs, 0.45, 2165600);
        cmp_pairs!(pairs, 0.45, 2162100);
        cmp_pairs!(pairs, 0.46, 2162000);
        cmp_pairs!(pairs, 0.46, 2158600);
        cmp_pairs!(pairs, 0.47000000000000003, 2158500);
        cmp_pairs!(pairs, 0.47, 2155100);
        cmp_pairs!(pairs, 0.48, 2155000);
        cmp_pairs!(pairs, 0.48, 2151700);
        cmp_pairs!(pairs, 0.49, 2151600);
        cmp_pairs!(pairs, 0.49, 2148400);
        cmp_pairs!(pairs, 0.5, 2148300);
        cmp_pairs!(pairs, 0.5, 2145100);
        cmp_pairs!(pairs, 0.51, 2145000);
        cmp_pairs!(pairs, 0.51, 2141800);
        cmp_pairs!(pairs, 0.52, 2141700);
        cmp_pairs!(pairs, 0.52, 2138600);
        cmp_pairs!(pairs, 0.53, 2138500);
        cmp_pairs!(pairs, 0.53, 2135500);
        cmp_pairs!(pairs, 0.54, 2135400);
        cmp_pairs!(pairs, 0.54, 2132400);
        cmp_pairs!(pairs, 0.55, 2132300);
        cmp_pairs!(pairs, 0.55, 2129400);
        cmp_pairs!(pairs, 0.56, 2129300);
        cmp_pairs!(pairs, 0.56, 2126400);
        cmp_pairs!(pairs, 0.5700000000000001, 2126300);
        cmp_pairs!(pairs, 0.57, 2123400);
        cmp_pairs!(pairs, 0.58, 2123300);
        cmp_pairs!(pairs, 0.58, 2120500);
    }
    
    #[tokio::test]
    pub async fn test_get_underlying_dw_price_table_baba_call ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_baba_call_url!().into_boxed_str ( ), target_json_baba_call!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_table(& DWInfo::from_str ( "BABA28C2703A" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price table: {:?}", out.err() );
        
        let table = out.unwrap ( );
        
        // check details
        assert_eq ! ( table.keys ( ).len ( ), 41 );

        cmp_table!(table, 0.17, 8530);
        cmp_table!(table, 0.17, 8525);
        cmp_table!(table, 0.17, 8520);
        cmp_table!(table, 0.17, 8515);
        cmp_table!(table, 0.17, 8510);
        cmp_table!(table, 0.17, 8505);
        cmp_table!(table, 0.17, 8500);
        cmp_table!(table, 0.17, 8495);
        cmp_table!(table, 0.17, 8490);
        cmp_table!(table, 0.17, 8485);
        cmp_table!(table, 0.17, 8480);
        cmp_table!(table, 0.16, 8475);
        cmp_table!(table, 0.16, 8470);
        cmp_table!(table, 0.16, 8465);
        cmp_table!(table, 0.16, 8460);
        cmp_table!(table, 0.16, 8455);
        cmp_table!(table, 0.16, 8450);
        cmp_table!(table, 0.16, 8445);
        cmp_table!(table, 0.16, 8440);
        cmp_table!(table, 0.16, 8435);
        cmp_table!(table, 0.16, 8430);
        cmp_table!(table, 0.16, 8425);
        cmp_table!(table, 0.16, 8420);
        cmp_table!(table, 0.16, 8415);
        cmp_table!(table, 0.16, 8410);
        cmp_table!(table, 0.16, 8405);
        cmp_table!(table, 0.16, 8400);
        cmp_table!(table, 0.15, 8395);
        cmp_table!(table, 0.15, 8390);
        cmp_table!(table, 0.15, 8385);
        cmp_table!(table, 0.15, 8380);
        cmp_table!(table, 0.15, 8375);
        cmp_table!(table, 0.15, 8370);
        cmp_table!(table, 0.15, 8365);
        cmp_table!(table, 0.15, 8360);
        cmp_table!(table, 0.15, 8355);
        cmp_table!(table, 0.15, 8350);
        cmp_table!(table, 0.15, 8345);
        cmp_table!(table, 0.15, 8340);
        cmp_table!(table, 0.15, 8335);
        cmp_table!(table, 0.15, 8330);

    }

    #[tokio::test]
    pub async fn test_get_underlying_dw_price_pairs_baba_call ( ) {
        setup ( );
        HTML_MAP.with ( |html_map| {
            let mut result = html_map.borrow_mut ( );
            result.insert ( target_html_baba_call_url!().into_boxed_str ( ), target_json_baba_call!().to_string ( ) );
        } );
        
        let out = DW28::get_underlying_dw_price_pairs(& DWInfo::from_str ( "BABA28C2703A" ).unwrap ( ) )
            .await;
        
        assert ! ( out.is_ok ( ), "Failed to get underlying-DW price pairs: {:?}", out.err() );
        
        let pairs = out.unwrap ( );
        
        // check details
        assert_eq ! ( pairs.len ( ), 41 );

        cmp_pairs!(pairs, 0.17, 8530);
        cmp_pairs!(pairs, 0.17, 8525);
        cmp_pairs!(pairs, 0.17, 8520);
        cmp_pairs!(pairs, 0.17, 8515);
        cmp_pairs!(pairs, 0.17, 8510);
        cmp_pairs!(pairs, 0.17, 8505);
        cmp_pairs!(pairs, 0.17, 8500);
        cmp_pairs!(pairs, 0.17, 8495);
        cmp_pairs!(pairs, 0.17, 8490);
        cmp_pairs!(pairs, 0.17, 8485);
        cmp_pairs!(pairs, 0.17, 8480);
        cmp_pairs!(pairs, 0.16, 8475);
        cmp_pairs!(pairs, 0.16, 8470);
        cmp_pairs!(pairs, 0.16, 8465);
        cmp_pairs!(pairs, 0.16, 8460);
        cmp_pairs!(pairs, 0.16, 8455);
        cmp_pairs!(pairs, 0.16, 8450);
        cmp_pairs!(pairs, 0.16, 8445);
        cmp_pairs!(pairs, 0.16, 8440);
        cmp_pairs!(pairs, 0.16, 8435);
        cmp_pairs!(pairs, 0.16, 8430);
        cmp_pairs!(pairs, 0.16, 8425);
        cmp_pairs!(pairs, 0.16, 8420);
        cmp_pairs!(pairs, 0.16, 8415);
        cmp_pairs!(pairs, 0.16, 8410);
        cmp_pairs!(pairs, 0.16, 8405);
        cmp_pairs!(pairs, 0.16, 8400);
        cmp_pairs!(pairs, 0.15, 8395);
        cmp_pairs!(pairs, 0.15, 8390);
        cmp_pairs!(pairs, 0.15, 8385);
        cmp_pairs!(pairs, 0.15, 8380);
        cmp_pairs!(pairs, 0.15, 8375);
        cmp_pairs!(pairs, 0.15, 8370);
        cmp_pairs!(pairs, 0.15, 8365);
        cmp_pairs!(pairs, 0.15, 8360);
        cmp_pairs!(pairs, 0.15, 8355);
        cmp_pairs!(pairs, 0.15, 8350);
        cmp_pairs!(pairs, 0.15, 8345);
        cmp_pairs!(pairs, 0.15, 8340);
        cmp_pairs!(pairs, 0.15, 8335);
        cmp_pairs!(pairs, 0.15, 8330);

    }
}
