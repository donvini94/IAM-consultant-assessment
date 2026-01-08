#!/bin/bash
# Run both HR System and Target SaaS SCIM API

set -e

echo "Building workspace..."
cargo build --workspace --quiet

echo ""
echo "Starting HR System (Port 3000)..."
cargo run -p hr-system > hr-system.log 2>&1 &
HR_PID=$!

echo "Starting Target SaaS (Port 3001)..."
cargo run -p target-saas > target-saas.log 2>&1 &
SCIM_PID=$!

# Wait for systems to start
sleep 3

echo ""
echo "Systems are running!"
echo ""
echo "HR System:"
echo "   - API: http://localhost:3000"
echo "   - Swagger UI: http://localhost:3000/docs/"
echo "   - Health: http://localhost:3000/health"
echo "   - Database: hr-system.db (persistent)"
echo "   - Log: tail -f hr-system.log"
echo ""
echo "Target SaaS SCIM API:"
echo "   - API: http://localhost:3001"
echo "   - Discovery: http://localhost:3001/scim/v2/ServiceProviderConfig"
echo "   - Health: http://localhost:3001/health"
echo "   - Database: In-memory (resets on restart)"
echo "   - Log: tail -f target-saas.log"
echo ""
echo "To stop: kill $HR_PID $SCIM_PID"
echo "   Or use: pkill -f 'hr-system|target-saas'"
echo ""

# Keep script running
wait
