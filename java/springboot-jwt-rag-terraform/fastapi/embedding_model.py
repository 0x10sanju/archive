from sentence_transformers import SentenceTransformer
from dotenv import load_dotenv
from os import getenv

# 3

load_dotenv()

model = SentenceTransformer(getenv("BGE_SMALL_EN_V1_5"))

def EmbeddingModel(request) -> list[float] | None:
    documents = model.encode(request).tolist()

    if documents:
        return documents
    
    return None