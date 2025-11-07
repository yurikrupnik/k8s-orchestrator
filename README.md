# K8s Orchestrator

Unified Kubernetes orchestrator for managing local (Kind) and cloud (GKE, EKS, AKS) clusters with GitOps integration.

## Features

- **Multi-cluster management**: Kind, GKE, EKS, AKS support
- **GitOps integration**: Deploy from gitops-v2 repository
- **Real-time monitoring**: Node and pod metrics
- **KCL integration**: Uses dotconfig KCL patterns for local clusters
- **Config sync**: Sync configurations between repos
- **Resource metrics**: CPU, memory, and status tracking

## Quick Start

### Create a Local Cluster

```bash
k8so create --type local --name dev-cluster --workers 2
```

### Create a GKE Cluster

```bash
k8so create --type gke --name prod-cluster --workers 3
```

### List Clusters

```bash
k8so list
```

### Deploy from GitOps

```bash
k8so deploy --cluster dev-cluster --from ~/projects/gitops-v2
```

### Monitor Clusters

```bash
k8so monitor --all
```

### Show Metrics

```bash
k8so metrics --cluster dev-cluster
```

### Sync Configurations

```bash
k8so sync --source ~/private/playground --target ~/private/lili5
```

### Delete Cluster

```bash
k8so delete --name dev-cluster --force
```

## Commands

### `create`
Create a new Kubernetes cluster (local or cloud).

```bash
k8so create --type <local|gke|eks|aks> --name <name> [--workers <count>]
```

**Supported types:**
- `local` / `kind`: Local Kind cluster
- `gke` / `gcp`: Google Kubernetes Engine
- `eks` / `aws`: Amazon Elastic Kubernetes Service
- `aks` / `azure`: Azure Kubernetes Service

### `deploy`
Deploy manifests from GitOps repository to a cluster.

```bash
k8so deploy --cluster <name> [--from <gitops-path>]
```

Default GitOps path: `~/projects/gitops-v2`

### `monitor`
Monitor cluster status and resources.

```bash
k8so monitor [--all] [--cluster <name>]
```

### `sync`
Sync configurations between repositories.

```bash
k8so sync --source <path> --target <path>
```

Use cases:
- Sync playground apps to lili5 for production
- Sync validated configs to gitops-v2

### `list`
List all managed clusters.

```bash
k8so list
```

### `metrics`
Show detailed node and pod metrics for a cluster.

```bash
k8so metrics [--cluster <name>]
```

Displays:
- Node CPU/memory usage
- Pod resource consumption
- Node status

### `delete`
Delete a cluster permanently.

```bash
k8so delete --name <name> --force
```

## Architecture

```
┌─────────────────────┐
│ K8s Orchestrator    │
│     (k8so)          │
└──────────┬──────────┘
           │
    ┌──────┴──────┐
    │             │
┌───▼──┐      ┌───▼──┐
│Local │      │Cloud │
│(Kind)│      │(GKE) │
└───┬──┘      └───┬──┘
    │             │
    └─────┬───────┘
          │
    ┌─────▼─────┐
    │  GitOps   │
    │  (Flux)   │
    └───────────┘
```

## Integration

### With dotconfig
- Uses KCL cluster generation patterns
- Borrows operator metrics collection
- Integrates with Nu scripts

### With gitops-v2
- Deploys infrastructure from GitOps repo
- Monitors Flux sync status
- Manages External Secrets

### With credential-vault
- Syncs secrets to clusters
- Manages K8s External Secrets
- Handles credential rotation

### With agent-system
- Coordinated by cluster-agent
- Reports status to supervisor
- Automated deployments

## Configuration

Cluster configs stored in `~/.k8s-orchestrator/clusters/*.yaml`:

```yaml
name: dev-cluster
type: local
created_at: "2025-11-08T00:00:00Z"
workers: 2
gitops_repo: /Users/yurikrupnik/projects/gitops-v2
```

## Local Cluster Creation

Local clusters are created using KCL configs from dotconfig:

```bash
k8so create --type local --name dev --workers 2
```

This:
1. Generates Kind config via KCL
2. Creates cluster with `kind create cluster`
3. Installs Istio (if configured)
4. Bootstraps Flux from gitops-v2
5. Deploys initial resources

## Cloud Cluster Creation

Cloud clusters support:
- **GKE**: Google Cloud with regional/zonal clusters
- **EKS**: AWS with managed node groups
- **AKS**: Azure with virtual machine scale sets

## Monitoring

Real-time monitoring displays:
- Node status and health
- CPU/memory usage per node
- Pod distribution
- Resource allocation

## Development

```bash
cargo build --release
cargo test
```

## Environment Variables

- `KUBECONFIG`: Path to kubeconfig file
- `GCP_PROJECT_ID`: For GKE cluster creation
- `AWS_REGION`: For EKS cluster creation
- `AZURE_SUBSCRIPTION_ID`: For AKS cluster creation
