from sentence_transformers import SentenceTransformer
from torch import Tensor

model_path: str = "/home/sanju/hf-models/bge-small-en-v1.5"

model = SentenceTransformer(model_path)

sentence: str = "Sanju Sabu"

sentence_emb: Tensor = model.encode(sentence, convert_to_tensor=True)

print(len(sentence_emb))