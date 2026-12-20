from qdrant_client import QdrantClient

client = QdrantClient(url="http://localhost:6333")

var = client.retrieve(collection_name="clash_of_clans", ids=[1], with_vectors=True, with_payload=True)

# Print the whole output
print(var)

# Just the vectors
print(var[0].vector)

# Just the payload (Real Data)
print(var[0].vector)