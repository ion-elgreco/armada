// @generated — do not edit by hand.
#![allow(unexpected_cfgs)]
#![allow(clippy::empty_docs)]
#![allow(clippy::useless_borrows_in_formatting)]
#![allow(non_camel_case_types)]
#![allow(clippy::derivable_impls)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::doc_lazy_continuation)]

use std::collections::HashMap;

#[cfg(feature = "python")]
#[allow(clippy::clone_on_copy)]
pub mod pyo3_impls;
#[cfg(feature = "python")]
pub use pyo3_impls::*;

pub type PropertyMap = HashMap<String, serde_json::Value>;
pub mod api {
    include!("./api.rs");
}

pub mod k8s {
    pub mod io {
        pub mod api {
            pub mod core {
                pub mod v1 {
                    include!("./k8s.io.api.core.v1.rs");
                }
            }

            pub mod networking {
                pub mod v1 {
                    include!("./k8s.io.api.networking.v1.rs");
                }
            }
        }

        pub mod apimachinery {
            pub mod pkg {
                pub mod api {
                    pub mod resource {
                        include!("./k8s.io.apimachinery.pkg.api.resource.rs");
                    }
                }

                pub mod apis {
                    pub mod meta {
                        pub mod v1 {
                            include!("./k8s.io.apimachinery.pkg.apis.meta.v1.rs");
                        }
                    }
                }

                pub mod util {
                    pub mod intstr {
                        include!("./k8s.io.apimachinery.pkg.util.intstr.rs");
                    }
                }
            }
        }
    }
}
