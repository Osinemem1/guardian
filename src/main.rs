use std::path::Path;
use std::fs;
use sha2::{Sha256, Digest};
use std::collections::{HashMap, HashSet};
use std::fs::File;


fn monitor_files(dir_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔍 Monitoring files against baseline...");


    let baseline_file = File::open("baseline.json")?;
    let baseline: HashMap<String, String> = serde_json::from_reader(baseline_file)?;

    let current_files = scan_current_files(dir_path)?;

    check_for_changes(&baseline, &current_files);

    Ok(())

}


fn scan_current_files(dir_path: &str) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let mut current_files = HashMap::new();
    let entries = fs::read_dir(dir_path)?;

    for entry in entries{
        let entry = entry?;
        let path = entry.path();


        if path.is_file(){
            if let Ok(hash) = hash_file(&path) {
                let filename = path.file_name().unwrap().to_string_lossy().to_string();
                current_files.insert(filename, hash);
            }
        }
    }

    Ok(current_files)
}


fn check_for_changes(baseline: &HashMap<String, String>, current: &HashMap<String, String>) {
    let baseline_set: HashSet<&String> = baseline.keys().collect();
    let current_set: HashSet<&String> = current.keys().collect();

    let new_files: Vec<_> = current_set.difference(&baseline_set).collect();
    let mut changes_detected = false;

    for file in new_files {
        println!("🚨 NEW FILE DETECTED: {}", file);

        changes_detected = true;
    }

    let deleted_files: Vec<_> = baseline_set.difference(&current_set).collect();

    for file in &deleted_files{
        println!("🚨 FILE DELETED: {}", file);
        changes_detected = true;
    }

    for (filename, baseline_hash) in baseline{
        if let Some(current_hash) = current.get(filename)
        {
            if baseline_hash != current_hash{
                println!("🚨 FILE MODIFIED: {} (Hash changed)", filename);
            }
        }
    }
if !changes_detected{
    println!("✅ No changes detected. System integrity maintained.");
}
}

fn main(){

    println!("🛡️ Guardian -File Integrity Monitor");
    println!("=====================================");


    let path_to_watch = "/etc";



    if !Path::new(path_to_watch).exists(){
        eprintln!("Error: path {} does not exist", path_to_watch);
        return;
    }

    if !Path::new("baseline.json").exists(){
        println!("Creating initial baseline...");
        
          match create_baseline(path_to_watch){
        Ok(_) => println!("✅ Baseline created successfully!"),
        Err(e) => eprintln!("❌ Error creating baseline: {}", e),
    }

    }else{
        println!("Running monitoring...");
        match monitor_files(path_to_watch){
            Ok(_) => println!("✅ Monitoring completed!"),
            Err(e) => eprintln!("❌ Error during monitoring: {}", e),
        }
    }

  
}

fn create_baseline(dir_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    
    let entries = fs::read_dir(dir_path)?;

    for entry in entries{
        let entry = entry?;
        let path = entry.path();

        if path.is_file(){
            match hash_file(&path){

       
            Ok(hash) => {
                println!("File: {:?} | Hash: {}", path.file_name().unwrap(), hash);

            }
            Err(e) => eprintln!("❌ Could not hash {:?}: {}", path.file_name().unwrap(), e),
        }
    }
}
       Ok(())
     }

     fn hash_file(file_path: &Path) -> Result<String, Box<dyn std::error::Error>> {
        let data = fs::read(file_path)?;

        let mut hasher = Sha256::new();
        hasher.update(&data);

        let result = hasher.finalize();
        Ok(format!("{:x}", result))
     }