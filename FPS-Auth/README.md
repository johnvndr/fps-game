# FPS Authentication Service

JWT-based authentication service for FPS games using AWS serverless architecture and existing DynamoDB database.

## Features

- **JWT Authentication**: Access and refresh tokens
- **Secure Password Hashing**: bcrypt with configurable cost
- **Account Security**: Failed login protection, account locking
- **Rate Limiting**: WAF protection against brute force attacks
- **Serverless Architecture**: AWS Lambda + API Gateway
- **Shared Database**: Uses existing FPS game database

## Security Features

- **Password Requirements**: Minimum 8 characters, special chars, numbers
- **Account Locking**: 5 failed attempts = 1 hour lock
- **JWT Expiry**: 1 hour access tokens, 30 day refresh tokens
- **WAF Protection**: Rate limiting and common attack prevention
- **bcrypt Hashing**: Cost factor 12 for password security

## API Endpoints

```
POST /auth/register    - User registration
POST /auth/login       - User authentication
POST /auth/refresh     - Token refresh
POST /auth/validate    - Token validation
GET  /auth/health      - Service health check
```

## Configuration

All parameters configurable via JSON or environment variables:

- `jwt_secret`: Secret key for token signing (256-bit minimum)
- `access_token_expiry_hours`: Access token lifetime (default: 1 hour)
- `password_min_length`: Minimum password length (default: 8)
- `bcrypt_cost`: Password hashing cost (default: 12)

## Database Integration

**Uses Existing DynamoDB Table** from FPS-Database service:
- `AUTH#{user_id}#USER` - User profiles with auth data
- `EMAIL#{email}#USER` - Email lookup index
- `USERNAME#{username}#USER` - Username uniqueness check

## Cost Optimization

**Monthly Cost** (10K users, 100K auth requests):
- **Lambda**: ~$10/month
- **API Gateway**: ~$5/month
- **WAF**: ~$5/month
- **DynamoDB**: Shared with game database
- **Total**: ~$20/month

## Quick Start

```bash
# Build and test
cargo build
cargo test

# Deploy to AWS
sam build
sam deploy --guided --parameter-overrides JWTSecret=your-256-bit-secret

# Test registration
curl -X POST https://api-url/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"player1","email":"player@example.com","password":"Password123!"}'

# Test login
curl -X POST https://api-url/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"player@example.com","password":"Password123!"}'
```

## Token Usage

**Access Token** (for game API calls):
```bash
curl -H "Authorization: Bearer eyJ0eXAiOiJKV1Q..." https://game-api/players/me
```

**Refresh Token** (to get new access token):
```bash
curl -X POST https://api-url/auth/refresh \
  -H "Content-Type: application/json" \
  -d '{"refresh_token":"eyJ0eXAiOiJKV1Q..."}'
```

## Security Best Practices

- Store JWT secret in AWS Secrets Manager
- Use HTTPS only in production
- Implement client-side token refresh logic
- Monitor failed login attempts
- Regular security audits

The service integrates seamlessly with your existing FPS game infrastructure and provides enterprise-grade authentication security.