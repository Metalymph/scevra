//! Contract permission and resource requirements.
//!
//! Requirements never grant host privileges or override
//! mandatory host resource limits.

/// Environmental permission requirements.
///
/// Contract v0 initially supports only an empty declaration.
/// Environmental capabilities are denied by default.
///
/// Future supported capabilities require independent host
/// authorization before execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PermissionRequirements {}

/// Resource requirements declared by a contract.
///
/// These requirements cannot override mandatory host limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceRequirements {
    /// Controls whether intra-task parallelism is permitted.
    ///
    /// `None` delegates the decision to host policy.
    /// `Some(false)` prohibits intra-task parallelism.
    /// `Some(true)` permits but does not require it.
    ///
    /// Independent execution instances are unaffected.
    pub parallelism: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_requirements_are_empty() {
        let requirements = PermissionRequirements::default();

        assert_eq!(requirements, PermissionRequirements {});
    }

    #[test]
    fn default_resources_delegate_to_host() {
        let resources = ResourceRequirements::default();

        assert_eq!(resources.parallelism, None);
    }

    #[test]
    fn explicit_parallelism_requirements_are_distinct() {
        let prohibited = ResourceRequirements {
            parallelism: Some(false),
        };

        let permitted = ResourceRequirements {
            parallelism: Some(true),
        };

        let delegated = ResourceRequirements::default();

        assert_ne!(prohibited, permitted);
        assert_ne!(prohibited, delegated);
        assert_ne!(permitted, delegated);

        assert_eq!(prohibited.parallelism, Some(false));
        assert_eq!(permitted.parallelism, Some(true));
    }
}
