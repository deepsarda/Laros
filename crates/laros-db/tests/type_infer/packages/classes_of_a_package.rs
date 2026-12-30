//! A class where its base class is expected, which it "fits by what it has, every field and every function that the
//! other type declares" (Compiler → 11. Type checking → At a package's and a binding file's boundary; API reference → 7.3
//! → Making a class instance, and handles), and one held as a record of yours.

use crate::rows_in_a_project::InProject;

use super::{DRAW, LEAFLET, STRIPE, mismatch};

/// In Leaflet, a `TileLayer` and a `Marker` are a `Layer`, and most functions give back `this`.
const PLACES: InProject<'static> = InProject {
    before: "\
import { Map, Layer, TileLayer, Marker, LatLng, LatLngLiteral } from \"leaflet\"
record Place { number lat; number lng }",
    beside: &[LEAFLET],
    ..DRAW
};

#[test]
fn a_class_is_given_where_its_base_class_is_expected() {
    PLACES.assert_types(&[
        (
            "function Result<Map, JsError> draw(Map map, TileLayer tiles) { return map.addLayer(tiles) }",
            &[
                "map: Map",
                "tiles: TileLayer",
                "map.addLayer(tiles): Result<Map, JsError>",
            ],
        ),
        (
            "function List<Layer> draw(TileLayer tiles, Marker marker) { return [tiles, marker] }",
            &[
                "tiles: TileLayer",
                "marker: Marker",
                "[tiles, marker]: List<Layer>",
            ],
        ),
        (
            "function Layer? draw(Marker? marker) { return marker }",
            &["marker: Marker?"],
        ),
    ]);
}

#[test]
fn an_instance_is_held_as_a_record_with_its_fields() {
    PLACES.assert_types(&[
        (
            "function Place draw(LatLng at) { return at }",
            &["at: LatLng"],
        ),
        (
            "function Result<number, JsError> draw(Marker marker) { Place place = marker.getLatLng()?\n return Ok(place.lat) }",
            &[
                "marker: Marker",
                "marker.getLatLng(): Result<LatLng, JsError>",
                "marker.getLatLng()?: LatLng",
                "place: Place",
                "place.lat: number",
                "Ok(place.lat): Result<number, JsError>",
            ],
        ),
    ]);
}

/// Nobody can change a field of these two types, so the error only names them.
#[test]
fn two_types_of_a_package_that_do_not_fit_are_named_and_no_field_is() {
    PLACES.assert_mistakes(vec![
        // Not every `Layer` is a `Marker`.
        (
            "function Marker draw(Layer layer) { return «layer» }",
            mismatch("Layer", "Marker"),
            "function Layer draw(Marker marker) { return marker }",
        ),
        (
            "function LatLng draw(LatLngLiteral at) { return «at» }",
            mismatch("LatLngLiteral", "LatLng"),
            "function LatLngLiteral draw(LatLng at) { return at }",
        ),
    ]);
    let billing = InProject {
        before: "import Stripe from \"stripe\"",
        beside: &[STRIPE],
        ..DRAW
    };
    billing.assert_mistakes(vec![(
        "function Stripe.TransferCreateParams draw(Stripe.Customer customer) { return «customer» }",
        mismatch("Stripe.Customer", "Stripe.TransferCreateParams"),
        "function Stripe.TransferCreateParams draw(Stripe.Customer customer) { return { currency: \"inr\", destination: customer.id } }",
    )]);
}
