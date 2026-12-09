// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

/// @notice Minimal role and ownership module for PORTLG.
/// @dev No external dependencies. The owner controls role administration.
contract PORTLGAccessManager {
    bytes32 public constant SECURITY_OPERATOR_ROLE =
        keccak256("SECURITY_OPERATOR_ROLE");
    bytes32 public constant GUARDIAN_ROLE =
        keccak256("GUARDIAN_ROLE");

    address public owner;
    address public pendingOwner;

    mapping(bytes32 => mapping(address => bool)) private roles;

    event RoleGranted(bytes32 indexed role, address indexed account, address indexed sender);
    event RoleRevoked(bytes32 indexed role, address indexed account, address indexed sender);
    event OwnershipTransferStarted(address indexed currentOwner, address indexed pendingOwner);
    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);

    modifier onlyOwner() {
        require(msg.sender == owner, "PORTLG: not owner");
        _;
    }

    constructor() {
        owner = msg.sender;
        roles[SECURITY_OPERATOR_ROLE][msg.sender] = true;
        emit RoleGranted(SECURITY_OPERATOR_ROLE, msg.sender, msg.sender);
    }

    function hasRole(bytes32 role, address account) external view returns (bool) {
        return roles[role][account];
    }

    function grantRole(bytes32 role, address account) external onlyOwner {
        require(role == SECURITY_OPERATOR_ROLE || role == GUARDIAN_ROLE, "PORTLG: unknown role");
        require(account != address(0), "PORTLG: zero account");
        require(!roles[role][account], "PORTLG: role already granted");
        roles[role][account] = true;
        emit RoleGranted(role, account, msg.sender);
    }

    function revokeRole(bytes32 role, address account) external onlyOwner {
        require(role == SECURITY_OPERATOR_ROLE || role == GUARDIAN_ROLE, "PORTLG: unknown role");
        require(roles[role][account], "PORTLG: role not granted");
        roles[role][account] = false;
        emit RoleRevoked(role, account, msg.sender);
    }

    /// @notice Starts a two-step ownership transfer. The new owner must accept.
    function transferOwnership(address newOwner) external onlyOwner {
        require(newOwner != address(0), "PORTLG: zero owner");
        require(newOwner != owner, "PORTLG: already owner");
        pendingOwner = newOwner;
        emit OwnershipTransferStarted(owner, newOwner);
    }

    function acceptOwnership() external {
        require(msg.sender == pendingOwner, "PORTLG: not pending owner");
        address previousOwner = owner;
        owner = msg.sender;
        pendingOwner = address(0);
        emit OwnershipTransferred(previousOwner, msg.sender);
    }
}

interface IPORTLGAccessManager {
    function owner() external view returns (address);
    function hasRole(bytes32 role, address account) external view returns (bool);
}

interface IPORTLGThreatRegistry {
    function accessManager() external view returns (address);
    function getRiskScore(address account) external view returns (uint8);
    function isBlocked(address account) external view returns (bool);
}

/// @notice Stores time-bounded risk assessments submitted by authorized operators.
/// @dev This registry does not discover threats by itself. A separate monitoring
///      service must analyze activity and submit signed/authorized assessments.
contract PORTLGThreatRegistry {
    bytes32 public constant SECURITY_OPERATOR_ROLE =
        keccak256("SECURITY_OPERATOR_ROLE");

    struct Assessment {
        uint8 score;          // 0 = lowest risk, 100 = highest risk
        uint64 validUntil;    // assessment expires at this timestamp
        bytes32 evidenceHash; // hash/pointer commitment; raw private data stays off-chain
    }

    IPORTLGAccessManager public immutable accessManager;
    uint8 public blockThreshold = 75;

    mapping(address => Assessment) private assessments;

    event RiskAssessmentUpdated(
        address indexed wallet,
        uint8 score,
        uint64 validUntil,
        bytes32 indexed evidenceHash,
        address indexed operator
    );
    event RiskAssessmentCleared(address indexed wallet, address indexed operator);
    event BlockThresholdUpdated(uint8 previousThreshold, uint8 newThreshold);

    modifier onlySecurityOperator() {
        require(
            accessManager.hasRole(SECURITY_OPERATOR_ROLE, msg.sender),
            "PORTLG: not security operator"
        );
        _;
    }

    modifier onlyOwner() {
        require(msg.sender == accessManager.owner(), "PORTLG: not owner");
        _;
    }

    constructor(address accessManager_) {
        require(accessManager_ != address(0), "PORTLG: zero manager");
        accessManager = IPORTLGAccessManager(accessManager_);
    }

    function setAssessment(
        address wallet,
        uint8 score,
        uint64 validUntil,
        bytes32 evidenceHash
    ) external onlySecurityOperator {
        require(wallet != address(0), "PORTLG: zero wallet");
        require(score <= 100, "PORTLG: score above 100");
        require(validUntil > block.timestamp, "PORTLG: assessment expired");
        assessments[wallet] = Assessment(score, validUntil, evidenceHash);
        emit RiskAssessmentUpdated(wallet, score, validUntil, evidenceHash, msg.sender);
    }

    function clearAssessment(address wallet) external onlySecurityOperator {
        require(wallet != address(0), "PORTLG: zero wallet");
        delete assessments[wallet];
        emit RiskAssessmentCleared(wallet, msg.sender);
    }

    function getAssessment(address wallet)
        external
        view
        returns (uint8 score, uint64 validUntil, bytes32 evidenceHash, bool active)
    {
        Assessment memory item = assessments[wallet];
        active = item.validUntil > block.timestamp;
        return (active ? item.score : 0, item.validUntil, item.evidenceHash, active);
    }

    function getRiskScore(address wallet) public view returns (uint8) {
        Assessment memory item = assessments[wallet];
        if (item.validUntil <= block.timestamp) return 0;
        return item.score;
    }

    function isBlocked(address wallet) external view returns (bool) {
        return getRiskScore(wallet) >= blockThreshold;
    }

    function setBlockThreshold(uint8 newThreshold) external onlyOwner {
        require(newThreshold > 0 && newThreshold <= 100, "PORTLG: invalid threshold");
        uint8 previous = blockThreshold;
        blockThreshold = newThreshold;
        emit BlockThresholdUpdated(previous, newThreshold);
    }
}

/// @notice Main entry point. It consults the access and risk modules before
///         allowing a protected action. Module changes are delayed by 24 hours.
contract PORTLGSecurityController {
    uint256 public constant MODULE_CHANGE_DELAY = 1 days;
    bytes32 public constant GUARDIAN_ROLE = keccak256("GUARDIAN_ROLE");

    IPORTLGAccessManager public immutable accessManager;
    IPORTLGThreatRegistry public threatRegistry;

    IPORTLGThreatRegistry public pendingThreatRegistry;
    uint64 public threatRegistryActivationTime;

    bool public paused;
    uint256 public actionCount;

    event EmergencyPaused(address indexed account);
    event EmergencyUnpaused(address indexed account);
    event ProtectedActionExecuted(address indexed account, bytes32 indexed actionId, uint256 actionNumber);
    event ThreatRegistryUpdateProposed(address indexed currentRegistry, address indexed proposedRegistry, uint64 activationTime);
    event ThreatRegistryUpdated(address indexed previousRegistry, address indexed newRegistry);

    modifier onlyOwner() {
        require(msg.sender == accessManager.owner(), "PORTLG: not owner");
        _;
    }

    modifier whenNotPaused() {
        require(!paused, "PORTLG: controller paused");
        _;
    }

    constructor(address accessManager_, address threatRegistry_) {
        require(accessManager_ != address(0), "PORTLG: zero manager");
        require(threatRegistry_ != address(0), "PORTLG: zero registry");
        IPORTLGAccessManager manager = IPORTLGAccessManager(accessManager_);
        require(
            IPORTLGThreatRegistry(threatRegistry_).accessManager() == accessManager_,
            "PORTLG: registry manager mismatch"
        );
        accessManager = manager;
        threatRegistry = IPORTLGThreatRegistry(threatRegistry_);
    }

    function pause() external {
        require(
            msg.sender == accessManager.owner()
                || accessManager.hasRole(GUARDIAN_ROLE, msg.sender),
            "PORTLG: not guardian or owner"
        );
        require(!paused, "PORTLG: already paused");
        paused = true;
        emit EmergencyPaused(msg.sender);
    }

    /// @dev Only the owner can resume operation; a guardian cannot unpause.
    function unpause() external onlyOwner {
        require(paused, "PORTLG: not paused");
        paused = false;
        emit EmergencyUnpaused(msg.sender);
    }

    function checkActionAllowed(address wallet) public view returns (bool) {
        return !paused && !threatRegistry.isBlocked(wallet);
    }

    function protectedAction(bytes32 actionId) external whenNotPaused {
        require(!threatRegistry.isBlocked(msg.sender), "PORTLG: high risk wallet");
        actionCount += 1;
        emit ProtectedActionExecuted(msg.sender, actionId, actionCount);
    }

    function proposeThreatRegistry(address newRegistry) external onlyOwner {
        require(newRegistry != address(0), "PORTLG: zero registry");
        require(newRegistry != address(threatRegistry), "PORTLG: same registry");
        require(
            IPORTLGThreatRegistry(newRegistry).accessManager() == address(accessManager),
            "PORTLG: registry manager mismatch"
        );
        pendingThreatRegistry = IPORTLGThreatRegistry(newRegistry);
        threatRegistryActivationTime = uint64(block.timestamp + MODULE_CHANGE_DELAY);
        emit ThreatRegistryUpdateProposed(
            address(threatRegistry),
            newRegistry,
            threatRegistryActivationTime
        );
    }

    function executeThreatRegistryUpdate() external onlyOwner {
        require(address(pendingThreatRegistry) != address(0), "PORTLG: no pending registry");
        require(block.timestamp >= threatRegistryActivationTime, "PORTLG: delay not elapsed");
        address previous = address(threatRegistry);
        threatRegistry = pendingThreatRegistry;
        delete pendingThreatRegistry;
        delete threatRegistryActivationTime;
        emit ThreatRegistryUpdated(previous, address(threatRegistry));
    }
}
