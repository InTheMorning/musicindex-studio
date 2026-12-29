use studio_core::change_set::{self, ChangeSet, RecipientOperation};
use studio_core::collection::Collection;
use studio_core::pipeline::PipelineError;

pub fn undo_last_catalog_step(collection: &Collection) -> Result<Option<ChangeSet>, PipelineError> {
    let set = change_set::change_sets(collection)?
        .into_iter()
        .find(|set| set.operation == RecipientOperation::Catalog)
        .expect("An open Catalog change set must exist.");
    let step = *set
        .catalog_steps
        .last()
        .expect("A Catalog step must exist.");
    change_set::undo_catalog_step(collection, set.id, step)
}
