mongosh <<EOF
use db;

db.createUser({
  user: '$MONGO_INITDB_USER',
  pwd: '$MONGO_INITDB_PWD',
  roles: [{
    role: 'readWrite',
    db: 'db'
  }]
});
db.createCollection('$MONGO_INITDB_COLLECTION');
EOF