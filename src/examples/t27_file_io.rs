// Topic 27: Files, paths, and I/O (uses the OS temp dir; cleans up after itself)
// Run: cargo run --example t27_file_io

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rust_examples_{}_{}", std::process::id(), name))
}

fn ex261() -> io::Result<()> {
    // Write and read a whole file
    let p = tmp("a.txt");
    fs::write(&p, "hello file")?;
    println!("{}", fs::read_to_string(&p)?);
    fs::remove_file(&p)
}

fn ex262() -> io::Result<()> {
    // File::create + write!/writeln!
    let p = tmp("b.txt");
    let mut f = File::create(&p)?;
    writeln!(f, "line one")?;
    writeln!(f, "line two")?;
    print!("{}", fs::read_to_string(&p)?);
    fs::remove_file(&p)
}

fn ex263() -> io::Result<()> {
    // Read line by line with BufReader
    let p = tmp("c.txt");
    fs::write(&p, "a\nb\nc\n")?;
    for line in BufReader::new(File::open(&p)?).lines() {
        print!("[{}]", line?);
    }
    println!();
    fs::remove_file(&p)
}

fn ex264() -> io::Result<()> {
    // Append with OpenOptions
    let p = tmp("d.txt");
    fs::write(&p, "one;")?;
    let mut f = OpenOptions::new().append(true).open(&p)?;
    f.write_all(b"two;")?;
    println!("{}", fs::read_to_string(&p)?);
    fs::remove_file(&p)
}

fn ex265() -> io::Result<()> {
    // Read into a byte buffer
    let p = tmp("e.bin");
    fs::write(&p, [1u8, 2, 3, 4])?;
    let mut buf = Vec::new();
    File::open(&p)?.read_to_end(&mut buf)?;
    println!("{:?}", buf);
    fs::remove_file(&p)
}

fn ex266() -> io::Result<()> {
    // Handle a missing file via error kind
    match File::open(tmp("does_not_exist")) {
        Ok(_) => println!("exists?!"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => println!("not found"),
        Err(e) => println!("other error: {e}"),
    }
    Ok(())
}

fn ex267() {
    // Path and PathBuf manipulation (no disk access)
    let p = Path::new("/home/user/notes.txt");
    println!("{:?} {:?} {:?}", p.file_name(), p.extension(), p.parent());
    let mut pb = PathBuf::from("/tmp");
    pb.push("x");
    pb.set_extension("md");
    println!("{}", pb.display());
}

fn ex268() -> io::Result<()> {
    // Directories: create, list, remove
    let d = tmp("dir");
    fs::create_dir_all(d.join("sub"))?;
    fs::write(d.join("f1.txt"), "x")?;
    let mut names: Vec<String> = fs::read_dir(&d)?
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    println!("{:?}", names);
    fs::remove_dir_all(&d)
}

fn ex269() -> io::Result<()> {
    // Metadata and BufWriter
    let p = tmp("g.txt");
    {
        let mut w = BufWriter::new(File::create(&p)?);
        for i in 0..3 { writeln!(w, "{i}")?; }
    } // flushed on drop
    let md = fs::metadata(&p)?;
    println!("{} bytes, file={}", md.len(), md.is_file());
    fs::remove_file(&p)
}

fn ex270() -> io::Result<()> {
    // Parse a CSV-like file into numbers; copy and rename
    let p = tmp("h.csv");
    fs::write(&p, "1,2,3\n4,5,6\n")?;
    let total: i32 = fs::read_to_string(&p)?
        .lines()
        .flat_map(|l| l.split(','))
        .filter_map(|s| s.parse::<i32>().ok())
        .sum();
    println!("total = {total}");
    let q = tmp("h2.csv");
    fs::copy(&p, &q)?;
    let r = tmp("h3.csv");
    fs::rename(&q, &r)?;
    println!("{}", r.exists());
    fs::remove_file(&p)?;
    fs::remove_file(&r)
}

fn main() -> io::Result<()> {
    ex261()?; ex262()?; ex263()?; ex264()?; ex265()?;
    ex266()?; ex267(); ex268()?; ex269()?; ex270()?;
    Ok(())
}
