# Blockchain developer

**DISCLAIMER**:
Make write operation on blockchain require wallet private key.
So there are two ways:
- write operation are processed on frontend side with direct Blockchain interaction (no backend involved)
- authentication and authorization is handled by backend, so:
1. contract is not 100% on chain in a sens, that it's not 100% functional without the backend
2. we need user to be authenticated for POST endpoints
3. backend will authorize user based on his identity and make a call to the contract  with IT'S own private key.
For the point of view of the contract all backend write calls (tx's) will be from 1 user - the backend.
- there is a way to use delegate (presigned) message, but because of some technical nuanced most of the wallets (ex. Metamask) not supports this

So i presume that you want me to implement 2 scenario - a contract with all write method closed to users and only available to the backend.
As this is a demo, i won't implement auth, metrics middlewares.

# Run 
To run the app: `just server`

To run server only: `just server`:
- server will be running on [localhost:3000](http://localhost:3000)
- swagger will be accessible on [localhost:3000/swagger-ui](http://localhost:3000/swagger-ui/)

To run local Anvil blockchain: `just blockchain`
