use std::collections::VecDeque;
#[derive(Debug)]
pub struct History {
    values: VecDeque<u64>,
    max: usize,
}
impl History {
    pub fn new(max: usize) -> Self {
        Self {
            values: VecDeque::new(),
            max,
        }
    }
    pub fn push(&mut self, value: u64) {
        if self.values.len() == self.max {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }
    pub fn values(&self) -> Vec<u64> {
        self.values.iter().copied().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retains_only_configured_capacity() {
        let mut h = History::new(2);
        h.push(1);
        h.push(2);
        h.push(3);
        assert_eq!(h.values(), vec![2, 3]);
    }
}
