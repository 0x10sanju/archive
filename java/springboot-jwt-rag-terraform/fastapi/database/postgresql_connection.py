import psycopg2
from dotenv import load_dotenv
from os import getenv

# 4

load_dotenv()

try:
    conn = psycopg2.connect(
        host = getenv("DATABASE_HOST"),
        user = getenv("POSTGRES_USER"),
        password = getenv("POSTGRES_PASSWORD"),
        database = getenv("POSTGRES_DB"),
        port = getenv("DATABASE_PORT")
    )

    cur = conn.cursor()

except Exception as e:
        print(e)
        raise

def response_from_db(embedding: list[float]) -> list[str] | None:
        cur.execute(
              """
              SELECT content FROM documents_table 
              WHERE 1 - (embedding <=> CAST(%s AS VECTOR)) >= 0.5
              ORDER BY embedding <=> CAST(%s AS VECTOR) 
              LIMIT 5
              """, (embedding, embedding)
        )
        result = cur.fetchall()

        if not result:
            return None
        
        return [row[0] for row in result]
