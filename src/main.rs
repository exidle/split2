struct SliceHolder<'a> {
    data: &'a str,
    len: usize,
    pos: usize,
}

impl<'a> SliceHolder<'a> {
    fn new(input: &'a str) -> SliceHolder<'a> {
        SliceHolder {
            data: input,
            len: input.len(),
            pos: 0,
        }
    }
}

impl<'a> Iterator for SliceHolder<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let last = self.pos;
        if let Some(pos) = self.data[last..].find(',') {
            self.pos = pos + last + 1;
            return Some(&self.data[last..pos + last]);
        } else if self.pos != self.len {
            let pos = self.pos;
            self.pos = self.len;
            return Some(&self.data[pos..]);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let mut itr = SliceHolder::new("");
        assert_eq!(itr.next(), None);
    }

    #[test]
    fn ascii() {
        let mut itr = SliceHolder::new("Brought,without,cover");
        assert_eq!(itr.next(), Some("Brought"));
        assert_eq!(itr.next(), Some("without"));
        assert_eq!(itr.next(), Some("cover"));
        assert_eq!(itr.next(), None);
    }

    #[test]
    fn unicode() {
        let mut itr = SliceHolder::new("Весело,ходили,весело");
        assert_eq!(itr.next(), Some("Весело"));
        assert_eq!(itr.next(), Some("ходили"));
        assert_eq!(itr.next(), Some("весело"));
        assert_eq!(itr.next(), None);
    }
}

fn main() {
    let s1 = "Hotel,Program,Hole,Jesus,Pony";

    // Collect into a vec
    let v2: Vec<_> = SliceHolder::new(s1).collect();

    print!("Got: ");
    if v2.len() > 1 {
        for x in &v2[..v2.len() - 1] {
            print!("{x}, ")
        }
    }
    println!("{}.", v2[v2.len() - 1]);

    // Create another presentation from sliced items
    let pres = String::from(v2[0]);
    let pres = v2[1..].iter().fold(pres, |acc, &x| format!("{acc} + {x}"));
    println!("Presentation: {}", pres);

    println!("Done!");
}
