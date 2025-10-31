use std::{
    collections::{HashMap, HashSet, VecDeque},
    process,
};

fn main() {
    let mut dictonary: HashMap<&str, Vec<&str>> = HashMap::new();

    dictonary.insert("hit", vec!["hot"]);
    dictonary.insert("hot", vec!["dot", "lot"]);
    dictonary.insert("dot", vec!["dog"]);
    dictonary.insert("lot", vec!["log"]);
    dictonary.insert("log", vec!["cog"]);
    dictonary.insert("dog", vec!["cog"]);

    let start: &str = "hit";
    let end: &str = "cog";

    let letter: Option<Vec<String>> = search(start, end, &dictonary);

    if let Some(p) = letter {
        println!("{}", p.join("-> "));
    } else {
        process::exit(1)
    }
}

fn search(start: &str, end: &str, dictonary: &HashMap<&str, Vec<&str>>) -> Option<Vec<String>> {
    let mut queue: VecDeque<(&str, Vec<String>)> = VecDeque::new();
    let mut searched: HashSet<&str> = HashSet::new();

    queue.push_back((start, vec![start.to_string()]));

    while let Some((current, path)) = queue.pop_front() {
        if searched.contains(current) {
            continue;
        };

        if current == end {
            return Some(path);
        };

        if let Some(list) = dictonary.get(current) {
            for latter in list {
                if !searched.contains(latter) {
                    let mut new_path: Vec<String> = path.clone();

                    new_path.push(latter.to_string());
                    queue.push_back((latter, new_path));
                    println!("{:?}", queue);
                }
            }
        }

        searched.insert(current);
    }

    None
}
