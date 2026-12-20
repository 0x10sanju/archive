FROM python:3.12-slim

WORKDIR /app

COPY requirements.txt .

RUN pip install --no-cache-dir torch --index-url https://download.pytorch.org/whl/cpu --timeout 600 --retries 10 && \
    pip install -r requirements.txt

COPY . . 

EXPOSE 8000

ENTRYPOINT ["fastapi", "run", "main.py"]