resource "aws_s3_bucket" "terraform_code" {
  bucket = "terraform-code"
  tags = {
    Name        = "terraform"
    Environment = "dev"
  }
}
