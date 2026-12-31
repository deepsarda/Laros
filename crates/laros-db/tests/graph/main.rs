//! The graph: what each function reads and needs, where each piece of code may run, and the plan of every
//! page (`docs/graph-plan.md`). [`left`] is the measure of it, and [`answers`] has what the design prints.

mod addresses;
mod answers;
mod apps;
mod callees;
mod constants;
mod contexts_of_declarations;
mod errors_in_lambdas;
mod errors_through_functions;
mod functions_of_stores;
mod graphs_of_live_values;
mod keys;
mod keys_of_parts;
mod layouts;
mod left;
mod links;
mod names_in_names;
mod printers;
mod routes;
mod skeletons;
mod skeletons_of_functions;
mod skeletons_with_uses;
mod summaries;
mod texts_and_attributes;
mod what_calls_are_given;
mod what_calls_do;
mod what_components_are_given;
