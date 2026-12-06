"""Hello World example for TARVIX."""

from tarvix import Tarvix

app = Tarvix(title="Hello World", version="1.0.0")


@app.get("/")
async def home():
    return {"message": "Hello from Tarvix"}


@app.get("/users/{user_id}")
async def get_user(user_id: int):
    return {"user_id": user_id, "name": "Example User"}


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)