# Quick Reference Card

## System URLs

### HR System (Port 3000)
```
Health:      http://localhost:3000/health
API:         http://localhost:3000/api/v1/employees
Swagger UI:  http://localhost:3000/docs/
OpenAPI:     http://localhost:3000/api-docs/openapi.json
```

### Target SaaS SCIM (Port 3001)
```
Health:      http://localhost:3001/health
Users:       http://localhost:3001/scim/v2/Users
Config:      http://localhost:3001/scim/v2/ServiceProviderConfig
Schemas:     http://localhost:3001/scim/v2/Schemas
Resources:   http://localhost:3001/scim/v2/ResourceTypes
```

## Quick Commands

### Start Systems
```bash
cargo run -p hr-system      # Terminal 1
cargo run -p target-saas    # Terminal 2
# OR
./run-all.sh
```

### Test HR API
```bash
# List employees
curl "http://localhost:3000/api/v1/employees?limit=5" | jq

# Filter by department
curl "http://localhost:3000/api/v1/employees?department=Engineering" | jq

# Get employee
curl http://localhost:3000/api/v1/employees/EMP00001 | jq
```

### Test SCIM API
```bash
# Discovery
curl http://localhost:3001/scim/v2/ServiceProviderConfig | jq
curl http://localhost:3001/scim/v2/Schemas | jq

# Create user
curl -X POST http://localhost:3001/scim/v2/Users \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
    "userName": "test.user",
    "name": {"givenName": "Test", "familyName": "User"},
    "emails": [{"value": "test@example.com", "primary": true}],
    "active": true
  }' | jq

# List users
curl http://localhost:3001/scim/v2/Users | jq

# Get user
curl http://localhost:3001/scim/v2/Users/{id} | jq

# Patch user
curl -X PATCH http://localhost:3001/scim/v2/Users/{id} \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
    "Operations": [{"op": "replace", "path": "active", "value": "false"}]
  }' | jq

# Delete user
curl -X DELETE http://localhost:3001/scim/v2/Users/{id}
```

## Schema Mapping

```
HR Employee           →  SCIM User
────────────────────     ────────────────────
employee_id           →  externalId
username              →  userName (required)
email                 →  emails[0].value
first_name            →  name.givenName
last_name             →  name.familyName
department            →  department
job_title             →  title
status ("ACTIVE")     →  active (true)
status (other)        →  active (false)
```

## Common Issues

```
Missing userName        → 400 Bad Request
Duplicate userName      → 409 Conflict
User not found          → 404 Not Found
Wrong Content-Type      → Use application/scim+json
Missing schemas field   → Required in SCIM requests
```

## Development

```bash
# Build
cargo build --workspace

# Run clippy
cargo clippy --workspace

# Clean
cargo clean

# Reset target database
rm target.db
```

## Files

```
HR System DB:      In-memory (resets on restart)
Target SaaS DB:    target.db (persists)
Logs:             hr-system.log, target-saas.log
```

## SCIM URNs

```
User schema:       urn:ietf:params:scim:schemas:core:2.0:User
List response:     urn:ietf:params:scim:api:messages:2.0:ListResponse
Patch request:     urn:ietf:params:scim:api:messages:2.0:PatchOp
Error response:    urn:ietf:params:scim:api:messages:2.0:Error
```
