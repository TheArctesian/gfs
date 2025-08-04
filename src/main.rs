use clap::{Parser, Subcommand};
use rustfs::{GraphFS, fuse_interface::FuseFS};
use std::sync::Arc;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rustfs")]
#[command(about = "A graph-based file system implementation in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Format a new filesystem
    Format {
        /// Device or file to format
        device: PathBuf,
        /// Size in blocks (4KB each)
        #[arg(short, long, default_value_t = 1024)]
        size: u64,
    },
    /// Mount a filesystem
    Mount {
        /// Device or file to mount
        device: PathBuf,
        /// Mount point
        mountpoint: PathBuf,
        /// Run in foreground
        #[arg(short, long)]
        foreground: bool,
    },
    /// Create a snapshot
    Snapshot {
        /// Device or file
        device: PathBuf,
        /// Snapshot name
        name: String,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Format { device, size } => {
            println!("Formatting {} with {} blocks...", device.display(), size);
            let mut gfs = GraphFS::new(size);
            gfs.format(&device)?;
            println!("Filesystem formatted successfully.");
        }
        Commands::Mount { device, mountpoint, foreground } => {
            #[cfg(feature = "fuse")]
            {
                use fuser::MountOption;
                
                println!("Mounting {} at {}...", device.display(), mountpoint.display());
                let mut gfs = GraphFS::new(1024);  // TODO: Read size from superblock
                gfs.mount(&device)?;
                
                let fuse_fs = FuseFS::new(Arc::new(gfs));
                let mut options = vec![
                    MountOption::RW,
                    MountOption::FSName("rustfs".to_string()),
                ];
                
                if !foreground {
                    options.push(MountOption::AutoUnmount);
                }
                
                fuse_fs.mount(mountpoint, &options)?;
            }
            
            #[cfg(not(feature = "fuse"))]
            {
                eprintln!("FUSE support not compiled. Build with --features fuse");
                std::process::exit(1);
            }
        }
        Commands::Snapshot { device, name } => {
            println!("Creating snapshot '{}' of {}...", name, device.display());
            let mut gfs = GraphFS::new(1024);
            gfs.mount(&device)?;
            let snapshot_id = gfs.snapshot(&name)?;
            println!("Snapshot created with ID: {:?}", snapshot_id);
        }
    }
    
    Ok(())
}
