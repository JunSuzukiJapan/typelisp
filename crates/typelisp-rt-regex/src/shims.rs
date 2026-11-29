//! The compiled-code shims of the regex builtins: a handle is a bare `i32`,
//! a `bool` a bare machine word, every other value a tagged heap value.

typelisp_rt::stream_shim!(rt_regex_compile, typelisp_mem::wk::F_REGEX_COMPILE, "regex-compile", [a: str], tagged, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_is_match, typelisp_mem::wk::F_REGEX_IS_MATCH, "regex-is-match", [a: handle, b: str], bool, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_match_first, typelisp_mem::wk::F_REGEX_MATCH_FIRST, "regex-match-first", [a: handle, b: str, c: bool], tagged, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_match_all, typelisp_mem::wk::F_REGEX_MATCH_ALL, "regex-match-all", [a: handle, b: str, c: bool], tagged, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_group_count, typelisp_mem::wk::F_REGEX_GROUP_COUNT, "regex-group-count", [a: handle], handle, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_group_index, typelisp_mem::wk::F_REGEX_GROUP_INDEX, "regex-group-index", [a: handle, b: str], tagged, via crate::regex_builtin::regex_builtin);
typelisp_rt::stream_shim!(rt_regex_replace, typelisp_mem::wk::F_REGEX_REPLACE, "regex-replace", [a: handle, b: str, c: str, d: int], tagged, via crate::regex_builtin::regex_builtin);
