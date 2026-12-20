from qdrant_client import QdrantClient
from sentence_transformers import SentenceTransformer

client = QdrantClient(host="localhost", port=6333)

model = SentenceTransformer("/home/sanju/hf-models/bge-small-en-v1.5")

sentence: str = "Barbarian"

emb_sentence: list[float] = model.encode(sentence, convert_to_numpy=True).tolist()

similar = client.query_points(
    collection_name="clash_of_clans",
    query=emb_sentence,
    limit=1,
    with_vectors=True
)

# Print everything
print(similar)

# Print the score
print(similar.points[0].score)

# Print the name
print(similar.points[0].payload['name'])

# Print the vector
print(similar.points[0].vector)