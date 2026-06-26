# BIOTEKENGINE Azure Container Instances Deployment
# NOTE: Local alternative — use deploy/docker/docker-compose.yml instead
# This is for users who NEED cloud deployment. Default is local-first.

terraform {
  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 3.0"
    }
  }
}

provider "azurerm" {
  features {}
}

variable "location" {
  default = "East US"
}

variable "biotekengine_image" {
  default = "ghcr.io/biotekengine/biotekengine:1.0.0-OMEGA"
}

resource "azurerm_resource_group" "biotekengine" {
  name     = "biotekengine-rg"
  location = var.location
}

resource "azurerm_container_group" "biotekengine" {
  name                = "biotekengine"
  location            = azurerm_resource_group.biotekengine.location
  resource_group_name = azurerm_resource_group.biotekengine.name
  ip_address_type     = "Private"  # No public IP — local-equivalent privacy
  os_type             = "Linux"
  restart_policy      = "Always"

  container {
    name   = "biotekengine"
    image  = var.biotekengine_image
    cpu    = "2"
    memory = "4"

    ports {
      port     = 8765
      protocol = "TCP"
    }
    ports {
      port     = 9090
      protocol = "TCP"
    }

    environment_variables = {
      BIOTEKENGINE_DATA_DIR = "/data"
      RUST_LOG             = "info"
    }

    secure_environment_variables = {
      SMTP_PASS         = "@Microsoft.KeyVault(SecretUri=${azurerm_key_vault_secret.smtp.id})"
      TWILIO_AUTH_TOKEN = "@Microsoft.KeyVault(SecretUri=${azurerm_key_vault_secret.twilio.id})"
    }

    volume {
      name                 = "data"
      mount_path           = "/data"
      storage_account_name = azurerm_storage_account.biotekengine.name
      storage_account_key  = azurerm_storage_account.biotekengine.primary_access_key
      share_name           = azurerm_storage_share.biotekengine.name
    }
  }
}

# Storage Account for persistent data
resource "azurerm_storage_account" "biotekengine" {
  name                     = "biotekenginedata"
  resource_group_name      = azurerm_resource_group.biotekengine.name
  location                 = azurerm_resource_group.biotekengine.location
  account_tier             = "Standard"
  account_replication_type = "LRS"
  min_tls_version          = "TLS1_2"

  blob_properties {
    versioning_enabled = true
  }
}

resource "azurerm_storage_share" "biotekengine" {
  name                 = "biotekengine-data"
  storage_account_name = azurerm_storage_account.biotekengine.name
  quota                = 50
}

# Key Vault for secrets
resource "azurerm_key_vault" "biotekengine" {
  name                = "biotekengine-kv"
  location            = azurerm_resource_group.biotekengine.location
  resource_group_name = azurerm_resource_group.biotekengine.name
  tenant_id           = data.azurerm_client_config.current.tenant_id
  sku_name            = "standard"

  purge_protection_enabled = true
}

data "azurerm_client_config" "current" {}

resource "azurerm_key_vault_secret" "smtp" {
  name         = "smtp-pass"
  value        = "REPLACE_WITH_SMTP_PASSWORD"
  key_vault_id = azurerm_key_vault.biotekengine.id
}

resource "azurerm_key_vault_secret" "twilio" {
  name         = "twilio-token"
  value        = "REPLACE_WITH_TWILIO_TOKEN"
  key_vault_id = azurerm_key_vault.biotekengine.id
}
