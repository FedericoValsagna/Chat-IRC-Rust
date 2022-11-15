use crate::threads::worker::{Job, Worker};
use crate::{
    client_handler::handler_client::Client,
};
use std::sync::{
    mpsc::{self, Sender},
    Arc, Mutex,
};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Signal>>,
}

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    Job(Job),
    DataToWrite(String),
    IsRegisteredUser(String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        // TODO: add validation for size less than zero
        // and return a Result
        let mut workers: Vec<Worker> = Vec::with_capacity(size);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        for _ in 0..size {
            workers.push(Worker::new(Arc::clone(&receiver)));
        }
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        if let Some(sender) = self.sender.as_ref() {
            if let Err(error) = sender.send(Signal::Job(job)) {
                eprintln!("Error: {:?}", error);
            }
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        for _ in &self.workers {
            if let Some(sender) = self.sender.as_ref() {
                if let Err(error) = sender.send(Signal::Terminate) {
                    println!("Error while sending terminate signal: {:?}", error);
                    return;
                }
            }
        }

        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                match thread.join() {
                    Ok(_) => {
                        println!("Shutting down worker...");
                    }
                    Err(e) => {
                        println!("Error while trying to shut down worker: {:?}", e);
                    }
                }
            }
        }
    }
}
