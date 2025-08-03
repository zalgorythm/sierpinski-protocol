import hashlib
import json
from time import time

class Block:
    def __init__(self, transactions, parent_hash):
        self.transactions = transactions
        self.timestamp = time()
        self.parent_hash = parent_hash
        self.child_hashes = [None, None, None]
        self.hash = self.calculate_hash()

    def calculate_hash(self):
        block_string = json.dumps(self.__dict__, sort_keys=True)
        return hashlib.sha256(block_string.encode()).hexdigest()

