use std::thread;
use std::sync::{mpsc, Arc, Mutex};

pub struct Worker {
    thread: thread::JoinHandle<()>,
}

pub type Job = Box<dyn FnOnce() + Send + 'static>;

impl Worker {
    pub fn new(receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv().unwrap();
            job();
        });
        Worker { thread }
    }
}
