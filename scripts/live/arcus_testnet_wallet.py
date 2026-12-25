"""
Create the throwaway wallet for the Arcus Spot testnet test, or show the existing one.

The private key is appended to .env and never printed. Send only testnet ETH to the address.

    uv run --no-sync --with eth-account python -m scripts.live.arcus_testnet_wallet
"""

from pathlib import Path

from dotenv import dotenv_values

KEY_NAME = "ARCUS_TESTNET_PRIVATE_KEY"


def main() -> int:
    """Print the testnet wallet address, creating the wallet when .env has none."""
    from eth_account import Account  # pyright: ignore[reportMissingImports]

    path = Path(__file__).resolve().parents[2] / ".env"
    key = dotenv_values(path).get(KEY_NAME)
    if key:
        print("Existing testnet wallet:", Account.from_key(key).address)
        return 0
    account = Account.create()
    text = path.read_text(encoding="utf-8") if path.exists() else ""
    gap = "" if not text or text.endswith("\n") else "\n"
    with path.open("a", encoding="utf-8") as file:
        file.write(f"{gap}{KEY_NAME}=0x{account.key.hex().removeprefix('0x')}\n")
    print("New testnet wallet:", account.address)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
