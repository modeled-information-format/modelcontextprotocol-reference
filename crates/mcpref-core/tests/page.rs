//! Pages of a list.

#[cfg(test)]
mod page {
    use mcpref_core::page;

    #[test]
    fn all_pages_joined_equal_the_list() {
        for (length, size) in [(0_u32, 3), (1, 3), (3, 3), (4, 3), (10, 3), (5, 0)] {
            let list: Vec<_> = (0..length).collect();
            let mut joined = Vec::new();
            let mut part = page(list.clone(), None, size).unwrap();
            while let Some(cursor) = part.next.take() {
                joined.append(&mut part.items);
                part = page(list.clone(), Some(&cursor), size).unwrap();
            }
            joined.append(&mut part.items);
            assert_eq!(joined, list);
        }
    }

    #[test]
    fn a_cursor_that_the_server_did_not_make_is_refused() {
        for cursor in [
            "",
            "0",
            "-1",
            "+3",
            "03",
            "2",
            "99",
            "x",
            "99999999999999999999999",
        ] {
            let error = page(vec![1, 2, 3, 4], Some(cursor), 3).unwrap_err();
            assert_eq!(error.code.0, -32602, "{cursor}");
        }
    }
}
