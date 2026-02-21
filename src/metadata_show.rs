use std::path::Path;
use walkdir::WalkDir;
use crate::cli::MetaDataShowArgs;
use crate::post_metadata::PostMetadata;

pub fn do_metadata_show(args: MetaDataShowArgs) {
    // make sure path exists
    if !args.path.exists() {
        eprintln!("Path {} does not exist!", args.path.display());
        return;
    }

    match args.path.is_dir() {
        true => {
            let iter = WalkDir::new(args.path)
                .max_depth(if args.recursive { usize::MAX } else { 1 })
                .into_iter()
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_file())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"));
            for file in iter {
                println!("{}:", file.path().display());
                single_file_metadata_show(file.path());
            }
        },
        // since it's not a dir and exists, it must be  a file
        false => {
            single_file_metadata_show(&args.path);
        }
    }
}

fn single_file_metadata_show(path: &Path) {
    match PostMetadata::from_file(&path) {
        Ok(metadata_vec) => print_file_metadata(metadata_vec),
        Err(err) => {
            eprintln!("Failed to show metadata of: {}: {}", path.display(), err)
        }
    }
}

fn print_file_metadata(metadata_vec: Vec<PostMetadata>)  {
    for m in &metadata_vec {
        println!("{}", m);
    }
}