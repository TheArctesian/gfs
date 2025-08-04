pub struct Bitmap {
    bits: Vec<u64>,
    size: usize,
}

impl Bitmap {
    pub fn new(size: usize) -> Self {
        let num_words = (size + 63) / 64;
        Bitmap {
            bits: vec![0; num_words],
            size,
        }
    }
    
    pub fn set(&mut self, index: usize) -> bool {
        if index >= self.size {
            return false;
        }
        
        let word_index = index / 64;
        let bit_index = index % 64;
        let mask = 1u64 << bit_index;
        
        let was_set = self.bits[word_index] & mask != 0;
        self.bits[word_index] |= mask;
        !was_set
    }
    
    pub fn clear(&mut self, index: usize) -> bool {
        if index >= self.size {
            return false;
        }
        
        let word_index = index / 64;
        let bit_index = index % 64;
        let mask = 1u64 << bit_index;
        
        let was_set = self.bits[word_index] & mask != 0;
        self.bits[word_index] &= !mask;
        was_set
    }
    
    pub fn get(&self, index: usize) -> bool {
        if index >= self.size {
            return false;
        }
        
        let word_index = index / 64;
        let bit_index = index % 64;
        let mask = 1u64 << bit_index;
        
        self.bits[word_index] & mask != 0
    }
    
    pub fn find_first_unset(&self) -> Option<usize> {
        for (word_index, &word) in self.bits.iter().enumerate() {
            if word != u64::MAX {
                let bit_index = word.leading_ones() as usize;
                let global_index = word_index * 64 + bit_index;
                if global_index < self.size {
                    return Some(global_index);
                }
            }
        }
        None
    }
    
    pub fn count_set(&self) -> usize {
        self.bits.iter().map(|word| word.count_ones() as usize).sum()
    }
    
    pub fn count_unset(&self) -> usize {
        self.size - self.count_set()
    }
}