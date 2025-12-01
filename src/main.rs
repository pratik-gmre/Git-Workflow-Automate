use std::process::{Command, exit};
use names::Generator;

fn update_commit_push(){
let add_command     = Command::new("git")
    .arg("add")
    .arg("-A")
    .output()
    .expect("failed to execute process");

if !add_command.status.success(){
    eprintln!("Error: Failed to add files");
    exit(1)
}
let commit_command = Command::new("git")
    .arg("commit")
    .arg("-m")
    .arg(name_generator())
    .output()
    .expect("Error:Failed to commit to git repo");

if !commit_command.status.success(){
    eprintln!("Error: Failed to commit files");
    exit(1)
}
let push_command = Command::new("git")
    .arg("push")
    .arg("origin")
    .arg("main")
    .output()
    .expect("Error: Failed to push to git repo");

if !push_command.status.success(){
    eprintln!("Error: Failed to push files");
    exit(1);
}
    println!("Successfullly added ,  commited , push all changes");








}



fn name_generator() -> String{
    let mut generator = Generator::default();
    generator.next().unwrap()
}

fn main(){
    update_commit_push();
}