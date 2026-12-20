from sentence_transformers import SentenceTransformer
from dotenv import load_dotenv
import os

# 3

load_dotenv()

model_name = os.getenv("BGE_SMALL_EN_V1_5")

if not model_name or not os.path.exists(model_name):
    model_name = "BAAI/bge-small-en-v1.5"

model = SentenceTransformer(model_name, device="cpu")

def EmbeddingModel(request) -> list[float] | None:
    documents = model.encode(request).tolist()

    if documents:
        return documents
    
    return None