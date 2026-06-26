# BIOTEKENGINE AWS ECS/Fargate Deployment
# NOTE: Local alternative — use deploy/docker/docker-compose.yml instead
# This is for users who NEED cloud deployment. Default is local-first.

terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

provider "aws" {
  region = var.aws_region
}

variable "aws_region" {
  default = "us-east-1"
}

variable "biotekengine_image" {
  default = "ghcr.io/biotekengine/biotekengine:1.0.0-OMEGA"
}

# VPC (minimal for local-equivalent privacy)
resource "aws_vpc" "biotekengine" {
  cidr_block           = "10.0.0.0/16"
  enable_dns_hostnames = true
  enable_dns_support   = true

  tags = {
    Name = "biotekengine-vpc"
  }
}

resource "aws_subnet" "biotekengine" {
  vpc_id                  = aws_vpc.biotekengine.id
  cidr_block              = "10.0.1.0/24"
  availability_zone       = "${var.aws_region}a"
  map_public_ip_on_launch = false  # No public IP — private only

  tags = {
    Name = "biotekengine-subnet"
  }
}

# ECS Cluster
resource "aws_ecs_cluster" "biotekengine" {
  name = "biotekengine-cluster"

  setting {
    name  = "containerInsights"
    value = "enabled"
  }
}

resource "aws_ecs_cluster_capacity_providers" "biotekengine" {
  cluster_name = aws_ecs_cluster.biotekengine.name

  capacity_providers = ["FARGATE"]

  default_capacity_provider_strategy {
    base              = 1
    weight            = 100
    capacity_provider = "FARGATE"
  }
}

# Task Definition
resource "aws_ecs_task_definition" "biotekengine" {
  family                   = "biotekengine"
  network_mode             = "awsvpc"
  requires_compatibilities = ["FARGATE"]
  cpu                      = "1024"
  memory                   = "2048"
  execution_role_arn       = aws_iam_role.ecs_execution.arn
  task_role_arn            = aws_iam_role.ecs_task.arn

  container_definitions = jsonencode([
    {
      name  = "biotekengine"
      image = var.biotekengine_image
      essential = true
      portMappings = [
        {
          containerPort = 8765
          protocol      = "tcp"
        },
        {
          containerPort = 9090
          protocol      = "tcp"
        }
      ]
      environment = [
        { name = "BIOTEKENGINE_DATA_DIR", value = "/data" },
        { name = "RUST_LOG", value = "info" }
      ]
      secrets = [
        { name = "SMTP_PASS", valueFrom = aws_secretsmanager_secret.smtp.arn },
        { name = "TWILIO_AUTH_TOKEN", valueFrom = aws_secretsmanager_secret.twilio.arn }
      ]
      mountPoints = [
        {
          sourceVolume  = "biotekengine-data"
          containerPath = "/data"
          readOnly      = false
        }
      ]
      logConfiguration = {
        logDriver = "awslogs"
        options = {
          awslogs-group         = aws_cloudwatch_log_group.biotekengine.name
          awslogs-region        = var.aws_region
          awslogs-stream-prefix = "ecs"
        }
      }
      ulimits = [
        {
          name      = "nofile"
          softLimit = 65536
          hardLimit = 65536
        }
      ]
    }
  ])

  volume {
    name = "biotekengine-data"
    efs_volume_configuration {
      file_system_id = aws_efs_file_system.biotekengine.id
      root_directory = "/"
    }
  }
}

# EFS for persistent storage (local-equivalent persistent volume)
resource "aws_efs_file_system" "biotekengine" {
  creation_token   = "biotekengine-data"
  encrypted          = true
  performance_mode = "generalPurpose"

  tags = {
    Name = "biotekengine-efs"
  }
}

# CloudWatch Log Group
resource "aws_cloudwatch_log_group" "biotekengine" {
  name              = "/ecs/biotekengine"
  retention_in_days = 30

  tags = {
    Name = "biotekengine-logs"
  }
}

# IAM Roles (minimal permissions)
resource "aws_iam_role" "ecs_execution" {
  name = "biotekengine-ecs-execution"

  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Action = "sts:AssumeRole"
        Effect = "Allow"
        Principal = {
          Service = "ecs-tasks.amazonaws.com"
        }
      }
    ]
  })
}

resource "aws_iam_role" "ecs_task" {
  name = "biotekengine-ecs-task"

  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Action = "sts:AssumeRole"
        Effect = "Allow"
        Principal = {
          Service = "ecs-tasks.amazonaws.com"
        }
      }
    ]
  })
}

# Secrets Manager
resource "aws_secretsmanager_secret" "smtp" {
  name = "biotekengine/smtp-pass"
}

resource "aws_secretsmanager_secret" "twilio" {
  name = "biotekengine/twilio-token"
}

# Security Group (lockdown — no inbound from internet)
resource "aws_security_group" "biotekengine" {
  name_prefix = "biotekengine-"
  vpc_id      = aws_vpc.biotekengine.id

  ingress {
    from_port   = 8765
    to_port     = 8765
    protocol    = "tcp"
    cidr_blocks = [aws_vpc.biotekengine.cidr_block]  # Internal only
  }

  ingress {
    from_port   = 9090
    to_port     = 9090
    protocol    = "tcp"
    cidr_blocks = [aws_vpc.biotekengine.cidr_block]
  }

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }

  tags = {
    Name = "biotekengine-sg"
  }
}

# ECS Service (no public load balancer — local-equivalent privacy)
resource "aws_ecs_service" "biotekengine" {
  name            = "biotekengine"
  cluster         = aws_ecs_cluster.biotekengine.id
  task_definition = aws_ecs_task_definition.biotekengine.arn
  desired_count   = 1
  launch_type     = "FARGATE"

  network_configuration {
    subnets          = [aws_subnet.biotekengine.id]
    security_groups  = [aws_security_group.biotekengine.id]
    assign_public_ip = false
  }

  deployment_circuit_breaker {
    enable   = true
    rollback = true
  }
}
