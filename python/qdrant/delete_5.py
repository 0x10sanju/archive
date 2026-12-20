from qdrant_client import QdrantClient
from qdrant_client import models

client = QdrantClient(host="localhost", port=6333)

# To print the existing collection names
print(client.get_collections())


# To delete a specific ID from the collection
client.delete(
    collection_name="clash_of_clans",
    points_selector=[1]
)

# To delete more than one ID from the collection
client.delete(
    collection_name="clash_of_clans",
    points_selector=[1,2,3]
)

# To delete based on a specific key from the payload
client.delete(
    collection_name="clash_of_clans",
    points_selector=models.FilterSelector(
        filter=models.Filter(
            must=[models.FieldCondition(
                key="type",
                match=models.MatchValue(value="elixir")
            )]
        )
    )
)

# To delete everything in a collection, similar to *
client.delete(
    collection_name="clash_of_clans",
    points_selector=models.FilterSelector(
        filter=models.Filter(must=[])
    )
)

# To delete an entire collection
client.delete_collection(collection_name="clash_of_clans")