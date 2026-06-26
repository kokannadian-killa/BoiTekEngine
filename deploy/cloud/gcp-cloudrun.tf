# BIOTEKENGINE GCP Cloud Run Deployment
# NOTE: Local alternative — use deploy/docker/docker-compose.yml instead
# This is for users who NEED cloud deployment. Default is local-first.

terraform {
  required_providers {
    google = {
      source  = "hashicorp/google"
      version = "~> 5.0"
    }
  }
}

provider "google" {
  project = var.project_id
  region  = var.region
}

variable "project_id" {
  description = "GCP Project ID"
}

variable "region" {
  default = "us-central1"
}

variable "biotekengine_image" {
  default = "ghcr.io/biotekengine/biotekengine:1.0.0-OMEGA"
}

# Cloud Run Service (private — no public access)
resource "google_cloud_run_v2_service" "biotekengine" {
  name     = "biotekengine"
  location = var.region
  ingress  = "INTERNAL_ONLY"  # No public access — local-equivalent privacy

  template {
    containers {
      image = var.biotekengine_image
      resources {
        limits = {
          cpu    = "2"
          memory = "4Gi"
        }
      }
      env {
        name  = "BIOTEKENGINE_DATA_DIR"
        value = "/data"
      }
      env {
        name  = "RUST_LOG"
        value = "info"
      }
      env {
        name = "SMTP_PASS"
        value_source {
          secret_key_ref {
            secret  = google_secret_manager_secret.smtp.secret_id
            version = "latest"
          }
        }
      }
      volume_mounts {
        name       = "data"
        mount_path = "/data"
      }
      ports {
        container_port = 8765
      }
      ports {
        container_port = 9090
      }
    }

    volumes {
      name = "data"
      gcs {
        bucket    = google_storage_bucket.biotekengine.name
        read_only = false
      }
    }

    scaling {
      min_instances = 1
      max_instances = 1  # Single sovereign instance
    }
  }
}

# Cloud Storage bucket for persistent data
resource "google_storage_bucket" "biotekengine" {
  name          = "${var.project_id}-biotekengine-data"
  location      = var.region
  force_destroy = false

  uniform_bucket_level_access = true

  encryption {
    default_kms_key_name = google_kms_crypto_key.biotekengine.id
  }

  versioning {
    enabled = true
  }

  lifecycle_rule {
    action {
      type = "Delete"
    }
    condition {
      age = 90  # Auto-delete after 90 days
    }
  }
}

# KMS for encryption at rest
resource "google_kms_key_ring" "biotekengine" {
  name     = "biotekengine-keyring"
  location = var.region
}

resource "google_kms_crypto_key" "biotekengine" {
  name     = "biotekengine-data-key"
  key_ring = google_kms_key_ring.biotekengine.id

  rotation_period = "7776000s"  # 90 days
}

# Secret Manager
resource "google_secret_manager_secret" "smtp" {
  secret_id = "biotekengine-smtp-pass"
  replication {
    auto {}
  }
}

resource "google_secret_manager_secret" "twilio" {
  secret_id = "biotekengine-twilio-token"
  replication {
    auto {}
  }
}

# VPC Connector (private — no public egress)
resource "google_vpc_access_connector" "biotekengine" {
  name          = "biotekengine-connector"
  region        = var.region
  network       = "default"
  ip_cidr_range = "10.8.0.0/28"
  min_throughput = 200
  max_throughput = 400
}
