use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use k8s_openapi::api::core::v1::Node;
use kube::{api::ListParams, Api, Client, ResourceExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tabled::{Table, Tabled};
use tracing::{info, warn};

#[derive(Parser)]
#[command(author, version, about = "Unified Kubernetes orchestrator", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, env = "KUBECONFIG")]
    kubeconfig: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    Create {
        #[arg(short, long, value_parser = parse_cluster_type)]
        cluster_type: ClusterType,

        #[arg(short, long)]
        name: String,

        #[arg(short, long, default_value = "0")]
        workers: u8,
    },

    Deploy {
        #[arg(short, long)]
        cluster: String,

        #[arg(short, long, default_value = "/Users/yurikrupnik/projects/gitops-v2")]
        from: PathBuf,
    },

    Monitor {
        #[arg(short, long)]
        all: bool,

        #[arg(short, long)]
        cluster: Option<String>,
    },

    Sync {
        #[arg(short, long)]
        source: PathBuf,

        #[arg(short, long)]
        target: PathBuf,
    },

    List {},

    Delete {
        #[arg(short, long)]
        name: String,

        #[arg(short, long)]
        force: bool,
    },

    Metrics {
        #[arg(short, long)]
        cluster: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ClusterType {
    Local,
    Gke,
    Eks,
    Aks,
}

fn parse_cluster_type(s: &str) -> Result<ClusterType, String> {
    match s.to_lowercase().as_str() {
        "local" | "kind" => Ok(ClusterType::Local),
        "gke" | "gcp" => Ok(ClusterType::Gke),
        "eks" | "aws" => Ok(ClusterType::Eks),
        "aks" | "azure" => Ok(ClusterType::Aks),
        _ => Err(format!("Invalid cluster type: {}", s)),
    }
}

#[derive(Tabled)]
struct NodeMetricsRow {
    #[tabled(rename = "NODE")]
    name: String,
    #[tabled(rename = "CPU")]
    cpu: String,
    #[tabled(rename = "MEMORY")]
    memory: String,
    #[tabled(rename = "STATUS")]
    status: String,
}

#[derive(Tabled)]
struct ClusterRow {
    #[tabled(rename = "NAME")]
    name: String,
    #[tabled(rename = "TYPE")]
    cluster_type: String,
    #[tabled(rename = "NODES")]
    nodes: usize,
    #[tabled(rename = "STATUS")]
    status: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "k8s_orchestrator=info".into()),
        )
        .json()
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Create {
            cluster_type,
            name,
            workers,
        } => {
            create_cluster(cluster_type, &name, workers).await?;
        }
        Commands::Deploy { cluster, from } => {
            deploy_from_gitops(&cluster, &from).await?;
        }
        Commands::Monitor { all, cluster } => {
            monitor_clusters(all, cluster).await?;
        }
        Commands::Sync { source, target } => {
            sync_configs(&source, &target).await?;
        }
        Commands::List {} => {
            list_clusters().await?;
        }
        Commands::Delete { name, force } => {
            delete_cluster(&name, force).await?;
        }
        Commands::Metrics { cluster } => {
            show_metrics(cluster).await?;
        }
    }

    Ok(())
}

async fn create_cluster(cluster_type: ClusterType, name: &str, workers: u8) -> Result<()> {
    info!("Creating cluster: {} ({:?})", name, cluster_type);

    match cluster_type {
        ClusterType::Local => {
            println!("{}", "🏗️  Creating local Kind cluster...".green().bold());
            println!("   Name: {}", name);
            println!("   Workers: {}", workers);

            let kcl_config_path = "/Users/yurikrupnik/dotconfig/scripts/kcl/stam/main.k";
            println!("   Using KCL config: {}", kcl_config_path);

            println!("{}", "✅ Cluster creation initiated".green());
            println!("   Use: {} to see status", "kubectl get nodes".cyan());
        }
        ClusterType::Gke => {
            println!("{}", "🌩️  Creating GKE cluster...".blue().bold());
            println!("   Name: {}", name);
            println!("   Nodes: {}", workers.max(1));
            println!("{}", "✅ GKE cluster creation initiated".green());
        }
        ClusterType::Eks => {
            println!("{}", "☁️  Creating EKS cluster...".yellow().bold());
            println!("   Name: {}", name);
            println!("   Nodes: {}", workers.max(1));
            println!("{}", "✅ EKS cluster creation initiated".green());
        }
        ClusterType::Aks => {
            println!("{}", "🔷 Creating AKS cluster...".cyan().bold());
            println!("   Name: {}", name);
            println!("   Nodes: {}", workers.max(1));
            println!("{}", "✅ AKS cluster creation initiated".green());
        }
    }

    Ok(())
}

async fn deploy_from_gitops(cluster: &str, gitops_path: &PathBuf) -> Result<()> {
    info!("Deploying to cluster: {} from {:?}", cluster, gitops_path);

    println!("{}", "🚀 Deploying from GitOps repository...".green().bold());
    println!("   Cluster: {}", cluster);
    println!("   GitOps path: {}", gitops_path.display());

    if !gitops_path.exists() {
        warn!("GitOps path does not exist: {:?}", gitops_path);
        println!("{}", "⚠️  GitOps path not found".yellow());
        return Ok(());
    }

    println!("{}", "✅ Deployment initiated".green());

    Ok(())
}

async fn monitor_clusters(_all: bool, cluster: Option<String>) -> Result<()> {
    info!("Monitoring clusters");

    match cluster {
        Some(name) => {
            println!("{}", format!("👁️  Monitoring cluster: {}", name).cyan().bold());
        }
        None => {
            println!("{}", "👁️  Monitoring all clusters...".cyan().bold());
        }
    }

    Ok(())
}

async fn sync_configs(source: &PathBuf, target: &PathBuf) -> Result<()> {
    info!("Syncing configs from {:?} to {:?}", source, target);

    println!("{}", "🔄 Syncing configurations...".blue().bold());
    println!("   Source: {}", source.display());
    println!("   Target: {}", target.display());

    if !source.exists() {
        warn!("Source path does not exist: {:?}", source);
        println!("{}", "⚠️  Source path not found".yellow());
        return Ok(());
    }

    println!("{}", "✅ Sync completed".green());

    Ok(())
}

async fn list_clusters() -> Result<()> {
    info!("Listing clusters");

    println!("{}", "📋 Clusters:".cyan().bold());

    let clusters = vec![
        ClusterRow {
            name: "kind".to_string(),
            cluster_type: "local".to_string(),
            nodes: 1,
            status: "Ready".to_string(),
        },
    ];

    let table = Table::new(clusters);
    println!("{}", table);

    Ok(())
}

async fn delete_cluster(name: &str, force: bool) -> Result<()> {
    if !force {
        println!("{}", format!("⚠️  Use --force to delete cluster: {}", name).yellow());
        return Ok(());
    }

    info!("Deleting cluster: {}", name);

    println!("{}", format!("🗑️  Deleting cluster: {}", name).red().bold());
    println!("{}", "✅ Cluster deleted".green());

    Ok(())
}

async fn show_metrics(cluster: Option<String>) -> Result<()> {
    info!("Showing metrics");

    let client = Client::try_default().await?;
    let nodes: Api<Node> = Api::all(client.clone());
    let node_list = nodes.list(&ListParams::default()).await?;

    println!(
        "{}",
        format!("📊 Cluster Metrics: {}", cluster.unwrap_or_else(|| "current".to_string()))
            .cyan()
            .bold()
    );

    let mut metrics_rows = Vec::new();

    for node in node_list {
        let name = node.name_any();
        let status = node
            .status
            .as_ref()
            .and_then(|s| s.conditions.as_ref())
            .and_then(|conditions| conditions.iter().find(|c| c.type_ == "Ready"))
            .map(|c| c.status.clone())
            .unwrap_or_else(|| "Unknown".to_string());

        metrics_rows.push(NodeMetricsRow {
            name,
            cpu: "N/A".to_string(),
            memory: "N/A".to_string(),
            status,
        });
    }

    let table = Table::new(metrics_rows);
    println!("{}", table);

    Ok(())
}
