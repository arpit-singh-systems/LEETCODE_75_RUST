use std::fmt::Debug;
struct RoundRobin<T> {
    items: Vec<T>,
    index: usize,
}


impl<T> RoundRobin<T> {
    fn new(items: Vec<T>) -> Self {
        Self {
            items,
            index: 0,
        }
    }

    fn next_item(&mut self) -> Option<&T> {
        if self.items.is_empty() {
            return None;
        }

        let current = &self.items[self.index];
        self.index = (self.index + 1) % self.items.len();
        Some(current)
    }
}

fn simulate_cycles<T:Debug>(rr: &mut RoundRobin<T>, cycles: usize) {
    for i in 1..=cycles {
        match rr.next_item() {
            Some(item) => println!("Cycle {:02} Received Items -> {:?}", i, item),
            None => println!("The Round Robin pool is empty!"),
        }
    }

}


pub fn round_robin() {
    let servers = vec!["Server-1", "Server-2", "Server-3", "Server-4"];
    let mut string_rr = RoundRobin::new(servers);

    println!("Testing Round Robin with string Server names");
    simulate_cycles(&mut string_rr, 5);

    let ids = vec![1, 2, 3, 4, 5];
    let mut int_rr = RoundRobin::new(ids);
    
    println!("\nTesing Round Robin with the user ids");
    simulate_cycles(&mut int_rr, 5);
}