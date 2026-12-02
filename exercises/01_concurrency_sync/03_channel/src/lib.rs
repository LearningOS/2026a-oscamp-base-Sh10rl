//! # Channel Communication
//!
//! In this exercise, you will use `std::sync::mpsc` channels to pass messages between threads.
//!
//! ## Concepts
//! - `mpsc::channel()` creates a multiple producer, single consumer channel
//! - `Sender::send()` sends a message
//! - `Receiver::recv()` receives a message
//! - Multiple producers can be created via `Sender::clone()`

use std::sync::mpsc;
use std::thread;

/// Create a producer thread that sends each element from items into the channel.
/// The main thread receives all messages and returns them.
pub fn simple_send_recv(items: Vec<String>) -> Vec<String> {
    // TODO: Create channel
    // TODO: Spawn thread to send each element in items
    // TODO: In main thread, receive all messages and collect into Vec
    // Hint: When all Senders are dropped, recv() returns Err
    let (tx, rx) = mpsc::channel();
    let mut messages = Vec::with_capacity(items.len());
    // thread start
    let handle = thread::spawn(move || {
        for item in items {
            tx.send(item).unwrap(); // returns Ok(String) or Err(msg), then use unwrap() to take the value
        }
    });
    // thread end

    while let Ok(message) = rx.recv() { // block and wait till the Receiver receive a new value
        messages.push(message);
    }
    // value all received
    
    handle.join().unwrap();
    messages
}

/// Create `n_producers` producer threads, each sending a message in format `"msg from {id}"`.
/// Collect all messages, sort them lexicographically, and return.
///
/// Hint: Use `tx.clone()` to create multiple senders. Note that the original tx must also be dropped.
pub fn multi_producer(n_producers: usize) -> Vec<String> {
    // TODO: Create channel
    // TODO: Clone a sender for each producer
    // TODO: Remember to drop the original sender, otherwise receiver won't finish
    // TODO: Collect all messages and sort

    // create a chnnel (channle will return a Sender and a Receiver) without specifying the element type
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::with_capacity(n_producers);

    for id in 0..n_producers {
        let tx_for_thread = tx.clone(); // create a new tx_for_thread each time

        // thread start
        let handle = thread::spawn(move || {
            tx_for_thread.send(format!("msg from {id}")).unwrap();
            // drop tx_for_thread automatically when thread end
        });
        // thread end

        handles.push(handle);
    }


    drop(tx);
    // create the return value
    let mut messages = Vec::with_capacity(n_producers);
    // take out elements from the channel one by one.
    // jump out automatically when the channel is empty (tx is gone)
    while let Ok(message) = rx.recv() { // Result 是 Err 就 跳出，是 Ok 就进入循环体
        messages.push(message);
    }
    for handle in handles {
        handle.join().unwrap();
    }

    // threads finish in arbitrary order; sort for a deterministic result
    messages.sort();
    messages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_send_recv() {
        let items = vec!["hello".into(), "world".into(), "rust".into()];
        let result = simple_send_recv(items.clone());
        assert_eq!(result, items);
    }

    #[test]
    fn test_simple_empty() {
        let result = simple_send_recv(vec![]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_multi_producer() {
        let result = multi_producer(3);
        assert_eq!(
            result,
            vec![
                "msg from 0".to_string(),
                "msg from 1".to_string(),
                "msg from 2".to_string(),
            ]
        );
    }

    #[test]
    fn test_multi_producer_single() {
        let result = multi_producer(1);
        assert_eq!(result, vec!["msg from 0".to_string()]);
    }
}
