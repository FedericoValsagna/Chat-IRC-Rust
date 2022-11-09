use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use super::thread_pool::Signal;

pub struct Worker {
    pub thread: Option<thread::JoinHandle<()>>,
}

pub type Job = Box<dyn FnOnce() + Send + 'static>;

impl Worker {
    pub fn new(receiver: Arc<Mutex<mpsc::Receiver<Signal>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let signal = receiver.lock().unwrap().recv().unwrap();
            match signal {
                Signal::Job(job) => {
                    job();
                }
                Signal::Terminate => {
                    break;
                }
                _ => {
                    break;
                }
            }
        });
        Worker {
            thread: Some(thread),
        }
    }
}
