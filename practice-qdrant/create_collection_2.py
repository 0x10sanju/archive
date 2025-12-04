from qdrant_client import QdrantClient
from qdrant_client.models import VectorParams, Distance

client = QdrantClient(url="http://localhost:6333")

# Create collection (similar to TABLES in SQL)

if not client.collection_exists("clash_of_clans"):
    client.create_collection(
        collection_name="clash_of_clans",
        vectors_config=VectorParams(
            size=384,
            distance=Distance.COSINE
        )
    )

# Get collection names
print(client.get_collections())
print(client.get_collection("clash_of_clans"))
