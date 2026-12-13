
macro_rules! gen_mock {
    ($mod:ident) => {
        use std::{thread, sync::{Arc, Mutex}};
        #[derive(Default)]
        pub struct TestState {
            pub count: u32,
            pub last_dw_symbol: String
        }
        lazy_static::lazy_static ! {
            pub static ref TEST_STATE: Arc<Mutex<HashMap<thread::ThreadId, TestState>>> = Arc::new(Mutex::new(HashMap::<_, _>::new()));
        }
    };
}
pub(crate) use gen_mock;

macro_rules! test_count {
    ($mod:ident) => {
        $mod::TEST_STATE
            .lock()
            .unwrap()
            .get(&std::thread::current().id())
            .unwrap_or(&$mod::TestState::default())
            .count
    };

    ($mod:ident, $new:expr) => { {
        #[cfg(test)] {
            let mut states = $mod::TEST_STATE
                .lock()
                .unwrap();

            match states.get_mut(&std::thread::current().id()) {
                None => {
                    states
                        .insert(
                            std::thread::current().id(),
                            $mod::TestState {
                                count: $new,
                                last_dw_symbol: "".to_string(),
                            }
                        );
                },
                Some(s) => {
                    s.count = $new;
                }
            }
        }
    } };
}

pub(crate) use test_count;

macro_rules! test_last_dw_symbol {
    ($mod:ident) => { {
        #[cfg(test)]
        $mod::TEST_STATE
            .lock()
            .unwrap()
            .get(&std::thread::current().id())
            .unwrap_or(&$mod::TestState::default())
            .last_dw_symbol
            .clone()
    } };

    ($mod:ident, $new:expr) => { {
        #[cfg(test)] {
            let mut states = $mod::TEST_STATE
                .lock()
                .unwrap();

            match states.get_mut(&thread::current().id()) {
                None => {
                    states
                        .insert(
                            std::thread::current().id(),
                            $mod::TestState {
                                count: 0,
                                last_dw_symbol: $new.to_string(),
                            }
                        );
                },
                Some(s) => {
                    s.last_dw_symbol = $new;
                }
            }
        }
    } };
}
#[cfg(test)]
pub(crate) use test_last_dw_symbol;

