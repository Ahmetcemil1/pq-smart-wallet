// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./QuantumWallet.sol";
import "@openzeppelin/contracts/utils/Create2.sol";

/**
 * @title QuantumWalletFactory
 * @dev Factory contract to deploy QuantumWallet instances deterministically using CREATE2.
 */
contract QuantumWalletFactory {
    IEntryPoint public immutable entryPoint;

    constructor(IEntryPoint _entryPoint) {
        entryPoint = _entryPoint;
    }

    /**
     * @dev Deploys a new QuantumWallet contract using CREATE2.
     * @param publicKey The ML-DSA-65 public key of the wallet.
     * @param salt A unique salt to allow multiple wallets for the same public key.
     */
    function createAccount(bytes calldata publicKey, uint256 salt) external returns (QuantumWallet ret) {
        address addr = getAddress(publicKey, salt);
        uint256 codeSize = addr.code.length;
        if (codeSize > 0) {
            return QuantumWallet(payable(addr));
        }
        ret = new QuantumWallet{salt: bytes32(salt)}(entryPoint, publicKey);
    }

    /**
     * @dev Calculates the counterfactual address of a QuantumWallet contract before it is deployed.
     * @param publicKey The ML-DSA-65 public key of the wallet.
     * @param salt A unique salt.
     */
    function getAddress(bytes calldata publicKey, uint256 salt) public view returns (address) {
        return Create2.computeAddress(
            bytes32(salt),
            keccak256(
                abi.encodePacked(
                    type(QuantumWallet).creationCode,
                    abi.encode(entryPoint, publicKey)
                )
            )
        );
    }
}
