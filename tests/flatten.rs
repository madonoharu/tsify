#![allow(dead_code)]

use indoc::indoc;
use pretty_assertions::assert_eq;
use tsify::Tsify;

#[test]
fn test_flatten() {
    /// Comment for A
    #[derive(Tsify)]
    struct A {
        /// Comment for a
        a: i32,
        /// Comment for b
        b: String,
    }

    /// Comment for B
    #[derive(Tsify)]
    struct B {
        /// Comment for extra
        #[serde(flatten)]
        extra: A,
        /// Comment for c
        c: i32,
    }

    assert_eq!(
        B::DECL,
        indoc! {"
            /**
             * Comment for B
             */
            export interface B extends A {
                /**
                 * Comment for c
                 */
                c: number;
            }"
        }
    );
}

#[test]
fn test_flatten_option() {
    /// Comment for A
    #[derive(Tsify)]
    struct A {
        /// Comment for a
        a: i32,
        /// Comment for b
        b: String,
    }

    /// Comment for B
    #[derive(Tsify)]
    struct B {
        /// Comment for extra
        #[serde(flatten)]
        extra: Option<A>,
        /// Comment for c
        c: i32,
    }

    assert_eq!(
        B::DECL,
        indoc! {"
            /**
             * Comment for B
             */
            export type B = { c: number } & (A | {});"
        }
    );
}

#[test]
fn test_flatten_generic_type_param() {
    #[derive(Tsify)]
    struct Wrapper<D> {
        id: String,
        #[serde(flatten)]
        detail: D,
    }

    assert_eq!(
        Wrapper::<()>::DECL,
        "export type Wrapper<D> = { id: string } & D;"
    );

    #[derive(Tsify)]
    struct Base {
        a: i32,
    }

    #[derive(Tsify)]
    struct MultiWrapper<D> {
        id: String,
        #[serde(flatten)]
        base: Base,
        #[serde(flatten)]
        detail: D,
    }

    assert_eq!(
        MultiWrapper::<()>::DECL,
        "export type MultiWrapper<D> = { id: string } & Base & D;"
    );

    #[derive(Tsify)]
    #[serde(tag = "kind")]
    struct TaggedWrapper<D> {
        id: String,
        #[serde(flatten)]
        detail: D,
    }

    assert_eq!(
        TaggedWrapper::<()>::DECL,
        r#"export type TaggedWrapper<D> = { kind: "TaggedWrapper"; id: string } & D;"#
    );
}

#[test]
fn test_flatten_generic_struct_ref() {
    #[derive(Tsify)]
    struct Inner<D> {
        detail: D,
    }

    #[derive(Tsify)]
    struct Outer<D> {
        id: String,
        #[serde(flatten)]
        inner: Inner<D>,
    }

    assert_eq!(
        Outer::<()>::DECL,
        indoc! {"
            export interface Outer<D> extends Inner<D> {
                id: string;
            }"
        }
    );
}
