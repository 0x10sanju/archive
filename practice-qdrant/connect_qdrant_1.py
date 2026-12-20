from qdrant_client import QdrantClient


# In Docker
"""
docker pull qdrant/qdrant

docker run -name qdrant -d -p 6333:6333 -p 6334:6334 qdrant/qdrant
"""

# Qdrant dashboard
# http://localhost:6333/dashboard

client = QdrantClient(url="http://localhost:6333")

# OR 

client = QdrantClient(host="localhost", port=6333)