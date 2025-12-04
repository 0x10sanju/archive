from qdrant_client import QdrantClient
from qdrant_client.models import Batch
from sentence_transformers import SentenceTransformer
import troops

model_path: str = "/home/sanju/hf-models/bge-small-en-v1.5"


client = QdrantClient(url="http://localhost:6333")
model = SentenceTransformer(model_path)


# Troops
elixir_troops: list[str] = troops.elixir_troops
dark_elixir_troops: list[str] = troops.dark_elixir_troops
super_troops: list[str] = troops.super_troops
builder_base_troops: list[str] = troops.builder_base_troops
clan_capital_troops: list[str] = troops.clan_capital_troops
temporary_troops: list[str] = troops.temporary_troops

# Embeddings
emb_elixir_troops: list[list[float]] = model.encode(elixir_troops, convert_to_numpy=True).tolist()
emb_dark_elixir_troops: list[list[float]] = model.encode(dark_elixir_troops, convert_to_numpy=True).tolist()
emb_super_troops: list[list[float]] = model.encode(super_troops, convert_to_numpy=True).tolist()
emb_builder_base_troops: list[list[float]] = model.encode(builder_base_troops, convert_to_numpy=True).tolist()
emb_clan_capital_troops: list[list[float]] = model.encode(clan_capital_troops, convert_to_numpy=True).tolist()
emb_temporary_troops: list[list[float]] = model.encode(temporary_troops, convert_to_numpy=True).tolist()

# Combine vectors
vectors: list[list[float]] =  emb_elixir_troops + emb_dark_elixir_troops + emb_super_troops  + emb_builder_base_troops + emb_clan_capital_troops + emb_temporary_troops

# Combined length of all the values
length = list(range(1, len(vectors) + 1)) 

# Combine payloads (Actual DATA)
payloads = (
    [{"section":"troops","type":"elixir","name":troop} for troop in elixir_troops] +
    [{"section":"troops","type":"dark_elixir","name":troop} for troop in dark_elixir_troops] +
    [{"section":"troops","type":"super","name":troop} for troop in super_troops] +
    [{"section":"troops","type":"builder_base","name":troop} for troop in builder_base_troops] +
    [{"section":"troops","type":"clan_capital","name":troop} for troop in clan_capital_troops] +
    [{"section":"troops","type":"temporary","name":troop} for troop in temporary_troops]
)

client.upsert(
    collection_name="clash_of_clans",
    points=Batch(
        ids=length,
        vectors=vectors,
        payloads=payloads
    )
)