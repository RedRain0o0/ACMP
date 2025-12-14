use std::io;
use rand::Rng;
use std::io::{Write, BufReader, BufRead, ErrorKind};
use std::fs::File;
use std::cmp::Ordering;
use std::thread;
use std::time::Duration;
use chrono::{DateTime, Datelike, Local, Timelike, Weekday};

fn main() {
    // Get the datetime
    let current_datetime = Local::now();
    let current_time = current_datetime.time();
    let current_date = current_datetime.date_naive();

    // Print date
    println!("The month is {}", current_date.month());
    if current_date.month() > 11 || current_date.month() < 3 {
        println!("The season is Winter");
    } else if current_date.month() > 2 || current_date.month() < 6 {
        println!("The season is Spring");
    } else if current_date.month() > 5 || current_date.month() < 9 {
        println!("The season is Summer");
    } else if current_date.month() > 8 || current_date.month() < 12 {
        println!("The season is Autumn");
    } else {
        println!("Something is very very wrong...");
    }

    // Print time
    println!("It is currently {}:{}:{}", current_time.hour(), current_time.minute(), current_time.second());
    println!("We will be playing track {}", current_time.hour());
    if current_date.weekday().number_from_sunday() == 6 && current_time.hour() > 5 { // Is it Saturday and past six?
        println!("K.K. Slider is playing now!");
    }
}
