mod resource;
mod resource_registry;
mod resource_registry_error;

pub use {
    resource::Resource, resource_registry::ResourceRegistry,
    resource_registry_error::ResourceRegistryError,
};
