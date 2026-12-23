<!-- translated-from: docs/ja/guide/from-common-lisp.md @ 808be64f6e3fba0756a64e462bf4ebacdf632ed7 -->
# 写给 Common Lisp 用户

typelisp 继承了 Common Lisp（以下简称 CL）的语法和许多函数名，但它是静态类型语言。因此，CL 的写法并不总能直接通过。
本指南汇总了熟悉 CL 的人容易遇到的问题，以及改写方法。

## 1. 没有 `nil` 和 `t`

布尔值是 `true` 和 `false`。`nil` 和 `t` 没有定义。

```lisp
(if (> x 0) "pos" "non-pos")
(defvar (debug bool) false)
```

- **只有 `bool` 能作为条件。** 把 `0` 或空列表写作条件是类型错误。没有"nil 以外都为真"的规则。
- **`if` 的 else 不能省略。** `(if c x)` 是错误。不需要 else 时使用 `when` / `unless`。
- **"没有值"用 `Option<T>` 表示。** 在 CL 中通过返回 nil 表示"没找到"的函数，在这里返回 `(Some x)` 或 `None`。

  ```lisp
  (match (position 3 (iter v))
    ((Some i) (println "found at ~a" i))
    ((None) (println "not found")))
  ```

- 空列表 `()` 根据上下文，或者是 Unit 类型的值（不返回任何东西的函数的返回值），或者是 S 表达式数据的空列表。它与
  `false` 是不同的值。

## 2. 写出类型

函数的参数和返回值必须写类型。

```lisp
(defun area ((w i32) (h i32)) i32
  (* w h))

(defun first-or<T> ((v Vector<T>) (default T)) T      ; 泛型函数
  (unwrap-or (first (iter v)) default))
```

- 不能写 `(defun f (x) x)` 这样没有类型的定义。
- `defvar` 等全局变量也要写类型：`(defvar (count int) 0)`。
- `the` 不是运行时检查，而是给类型检查器的注解。
- **没有在运行时检查类型的手段。** 没有 `typep` 和 `type-of`，因为值的类型在编译时就已确定。想接受几种类型之一时，
  用 `defenum` 创建和类型，或者使用 trait。
- `deftype` 是类型别名。不能创建 `(deftype small () '(integer 0 9))` 这样表示值范围的类型。

整数的默认类型 `int` 是任意精度的，与 CL 的 integer 一样大小没有上限。也有固定宽度的 `i8` 至 `i32` / `u8` 至
`u32`。没有 64 位的固定长度整数类型。

## 3. 把函数当作值

typelisp 不区分函数与变量的命名空间。函数名可以直接作为值传递。没有 `#'` 和 `funcall`。宏也属于同一个
命名空间，所以在同一模块中，函数、全局变量、宏中的任意两个都不能取同一个名字（不能像 CL 那样同时有名为
`list` 的函数和名为 `list` 的变量）。

```lisp
(defun twice ((x int)) int (* 2 x))
(defun apply-to ((f (fn (int) int)) (x int)) int
  (f x))                                  ; 不用 funcall，直接调用

(apply-to twice 5)                        ; 是 twice 而不是 #'twice
```

- `+` 或 `1+` 等内置函数，在参数类型像 `(fn (int) int)` 这样确定的位置，也可以直接作为值传递。传给 `foldl`、
  `map` 这类泛型函数时，无法确定是哪个类型的 `+`，请用 `lambda` 包裹。

  ```lisp
  (apply-to 1+ 5)                                          ; => 6
  (foldl (iter v) (lambda ((acc int) (x int)) int (+ acc x)) 0)
  ```

- 序列函数**对象在前，函数在后**：`(map it f)`、`(filter it f)`、`(foldl it f init)`。与 CL 的
  `(mapcar f list)` 顺序相反。
- 添加元素的 `push` 也是**对象在前**：`(push v 3)`。不能按 CL 的 `(push 3 place)` 的顺序书写，因为方法只根据
  第一个参数的类型选择（第 8 节）。
- `lambda` 不能使用 `&optional` 和 `&key`（可以使用 `&rest`）。
- **不能调用定义之前的函数。** 在 CL 中可以先调用以后才定义的函数，在这里会得到 `no such function`。相互递归的函数
  用 `defsignature` 先声明其中一个。

  ```lisp
  (defsignature odd2 (i32) bool)
  (defun even2 ((n i32)) bool (if (= n 0) true (odd2 (- n 1))))
  (defun odd2 ((n i32)) bool (if (= n 0) false (even2 (- n 1))))
  ```

## 4. 列表与 Vector

相当于 CL 列表的是 **S 表达式数据**，其类型是 `Option<Sexpr>`（空列表是 `None`）。`(list 1 2 3)` 和 `'(a b c)` 都
是这个类型。S 表达式数据是供宏和 `read` 处理的，普通的数据容器请使用 **`Vector<T>`**。

| 想做的事 | CL | typelisp |
|---|---|---|
| S 表达式的首部与其余 | `(car xs)` `(cdr xs)` | `(sexpr-car xs)` `(sexpr-cdr xs)` |
| 依次遍历 S 表达式列表 | `(dolist (x xs) ...)` | 相同 |
| 类型确定的元素序列 | 列表或向量 | `Vector<T>` |
| 序对 | `(cons a b)` | `(cons a b)`（类型是 `cons-cell<A,B>`） |
| 映射 | `(mapcar f xs)` | `(map (iter v) f)` |

`car` / `cdr` 是用 `cons` 创建的序对 `cons-cell<A,B>` 的访问器，不能用于 S 表达式列表。

`Vector` 和 CL 的向量一样可以用 `#(..)` 书写，打印出来也是 `#(..)`：

```lisp
(let ((v #(1 2)))
  (push v 3)
  (map (iter v) (lambda ((x int)) int (* x 10))))   ; => #(10 20 30)
```

与 CL 的不同有三点。元素类型必须一致（`#(1 "a")` 是类型错误）。每次求值都会创建新的向量，所以修改它不会影响下一次求值（在 CL 中修改字面量的结果是未定义的）。没有元素的 `#()` 要像 `(the Vector<int> #())` 这样加上类型。多维数组 `#2A((1 2) (3 4))` 的写法也与 CL 相同。

`map`、`filter`、`sort`、`find` 等序列函数作用于实现了 `Iter` trait 的值。`Vector` 要用 `(iter v)` 变成迭代器再传入。

`eq`・`eql`・`equalp` 与 CL 一样可用于任何类型的值。`equal` 是 `Equal` trait 的方法，只能用于实现了它的类型。
内置类型都实现了它，列表的 `equal` 就是 CL 的 `equal`。自定义类型写 `(impl Equal 类型 ...)` 就能决定比较方式。
`member`・`find`・`position`・`remove` 等默认使用的比较与 CL 一样是 `eql`。按内容查找字符串或列表时，与 CL 一样
写 `:test equal`（不需要 `#'`）：

```lisp
(member "b" (iter #("a" "b")))               ; => false（分别创建的字符串不 eql）
(member "b" (iter #("a" "b")) :test equal)   ; => true
```

`HashTable` 也与 CL 的 `make-hash-table` 一样，在创建时用 `:test` 选择键的比较方式，默认是 `eql`。以字符串为键时
写 `(HashTable::new :test 'equal)`。

## 5. 没有多值

没有 `values` 和 `multiple-value-bind`。在 CL 中返回多个值的函数，返回序对或结构体。

| CL | typelisp |
|---|---|
| `(floor 7 2)` → 3, 1 | `(floor-div 7 2)` → `car` 为 3、`cdr` 为 1 的 `cons-cell` |
| `(decode-universal-time t)` → 9 个值 | `decoded-time` 结构体 |
| `(read-from-string s)` → 值、位置 | `(read-from-string s)` 把值和位置的 `cons-cell` 放在 `Result` 中返回。只要值时用 `(read s)` |

## 6. 没有特殊变量（动态绑定）

`let` 总是词法绑定。即使用 `let` 重新绑定以 `defvar` 定义的变量，从那里调用的函数看到的仍是原来的值。

```lisp
(defvar (*depth* int) 1)
(defun show () () (println "~a" *depth*))
(let ((*depth* 2)) (show))       ; CL 中为 2，typelisp 中为 1
```

想临时改变 `*print-base*` 这类控制变量时，使用 `dlet`。它赋予新值，并且无论以何种方式退出主体都会恢复原值。

```lisp
(dlet ((*print-base* 16))
  (format false "~a" 255))       ; => "ff"
```

`dlet` 修改的是全局变量本身，所以不是按线程的绑定。

## 7. 没有采用条件系统

没有 `define-condition`、`handler-case`、`handler-bind`、`restart-case`、`error`、`signal`。它们与静态类型不相容。
取而代之，分别使用以下两种机制：

- **可恢复的失败返回 `Result<T,E>`。** 调用方用 `match` 区分 `Ok` / `Err`。没有相当于 Rust 的 `?` 的简写语法。

  ```lisp
(use std::num::parse-int)
  (match (parse-int "42x")
    ((Ok n) n)
    ((Err e) (progn (println "bad input: ~a" (message e)) 0)))
  ```

- **不可恢复的失败（bug）是 `panic`。** `(panic "message")`、把 `None` 传给 `unwrap`、除以 0、下标越界等都属于此类，
  程序会停止。`unwind-protect` 的清理在停止前执行。

错误类型由 `Error` trait 统一，用 `(message e)` 取出消息。创建自己的错误类型的方法见
[Option、Result 与错误类型](../reference/functions/option-result.md#3-错误类型与-error-trait)。`assert` 和 `warn`
可以像在 CL 中一样使用。

有 `catch` / `throw` / `unwind-protect`。但 `catch` 的标签仅限于不求值的符号字面量（`'done`），
并且 `throw` 到达同一标签但携带其他类型的 `catch` 时会报错。

## 8. 没有 CLOS

没有 `defclass`、`defgeneric` 和方法组合。

- 数据类型用 `defstruct`（结构体）和 `defenum`（和类型）定义。
- 没有 `defmethod`。方法用 `defun` 书写，按类型集中写在 `impl` 中（与 Rust 的固有 impl 相同的形式）。调用目标只由**第一个参数的静态类型**决定，不进行多重分派。

  ```lisp
  (defstruct point (x i32) (y i32))

  (impl point
    (defun new ((x i32) (y i32)) point (make-instance 'point :x x :y y))   ; 静态方法
    (defun norm2 (self) i32 (+ (* self::x self::x) (* self::y self::y))))  ; 方法

  (norm2 (point::new 3 4))   ; => 25
  ```

- 特化到 `t` 的默认方法与针对各个类的方法的组合，用 trait 来写。

  ```lisp
  (deftrait Describe ()
    (defun describe (self) string))
  (impl Describe int
    (defun describe (self) string "an int"))
  (impl<T> Describe T
    (defun describe (self) string "something"))

  (describe 1)     ; => "an int"
  (describe "s")   ; => "something"
  ```

- 如果想要接近 CL 的 `defgeneric` / `defmethod` 的写法，可以用宏来实现。下面的 `def-method` 会展开为与方法同名的 trait 的 `impl`。

  ```lisp
  (defmacro def-generic (name params ret)
    `(deftrait ,name () (defun ,name (self ,@params) ,ret)))

  (defmacro def-method (name params ret &rest body)
    (match params
      ((Some (Sexpr::Cons (Sexpr::Cons var (Sexpr::Cons ty _)) more))
       `(impl ,name ,ty
          (defun ,name (self ,@more) ,ret
            (let ((,var self)) ,@body))))
      (_ (panic "def-method: the first parameter is (name Type)"))))

  (def-generic label ((prefix string)) string)
  (def-method label ((n int) (prefix string)) string
    (format false "~a: int ~a" prefix n))
  (def-method label ((s string) (prefix string)) string
    (format false "~a: string ~a" prefix s))

  (label 1 "a")     ; => "a: int 1"
  (label "x" "b")   ; => "b: string x"
  ```

  `defmethod` 是保留字，因此宏要使用别的名字。`def-generic` 不能省略，同名方法的参数类型（第一个参数除外）和返回类型都要与那里声明的一致。在这里，调用目标同样只由第一个参数的类型决定。
- 要让不同类型拥有共同的操作，使用 trait（`deftrait` / `impl`）。处理内部类型在运行时才确定的值时，使用 `:dyn Trait`
  类型（[语法参考 3.9](../reference/syntax.md#39-deftrait--impl--trait-机制)）。

`defstruct` 的区别：

- 值与 CLOS 一样用 `make-instance` 创建：`(make-instance 'point :x 1 :y 2)`。不会生成 `make-point`，也没有
  `:constructor` 选项。想要有名字的构造函数时，在 `impl` 中写成静态方法（上面的 `point::new`）。
- 访问器除了 `(x p)`，也可以写成 `p::x`。用 `(setf p::x 5)` 修改。
- 不会生成谓词（`point-p`）。没有 `:conc-name`、`:type`、`:named`。
- `:include` 只是继承槽，并不会成为父类型的子类型。

## 9. 用模块代替包

没有包。命名空间是模块，文件本身就是模块。用 `module::name` 代替 `pkg:symbol`，用 `use` 引入
（[模块与文件结构](modules.md)）。

关键字 `:foo` 是存在的，与 CL 一样求值为自身，并属于关键字专用命名空间 `keyword`。
`(std::symbol::symbol->string :foo)` 返回 `"foo"`，`(intern "foo" "keyword")` 返回 `:foo`。
`intern` 的第 2 个参数是模块路径，而不是包名。

## 10. 读取与语法的区别

- 区分大小写。`foo` 和 `Foo` 是不同的符号，按读取时的拼写打印。CL 的读取器默认转为大写，而 typelisp
  与 `readtable-case` 为 `:preserve` 的 CL 一样按书写读取。类型名以大写字母开头（`Option`、`Vector`
  等）。
- 没有 `#'`（第 3 节）。不能读取复数字面量 `#c(...)`，复数用 `(complex 1.0 2.0)` 创建。
- 扩展 `loop` 的子句用关键字书写：`(loop :for i :from 1 :to 3 :collect i)`。不以关键字开头的 `loop` 是简单的无限
  循环，用 `(break)` 或 `(return 值)` 退出。`return` 退出的是最内层的循环（退出函数用 `return-from`）。
- `format` 的输出目标是 `false`（返回字符串）、`true`（标准输出）或流。格式指令与 CL 相同。
- 从字符串读取用 `(read "...")`，从流读取用 `(read-sexpr s)`。两者都返回 `Result`。
- `*read-eval*` 的默认值是 `false`（CL 是 `t`）。`read` 等读取的文本中的 `#.` 只有设为 `true` 时才求值。
  程序自身源代码中的 `#.` 总是求值。只读取数据时，有既不用 `#.` 也不用读取器宏的 `read-data`。
- `eval` 在求值之前对传入的表达式进行类型检查，返回 `Result`。与源代码中一样不能前向引用。
- 没有 `eval-when`。
- 函数名不使用 `?` 或 `!` 后缀。谓词与 CL 一样用 `-p` / `p`（`zerop`、`sexpr-null`），或者在前面加 `is-`（`is-some`）。

## 11. 名称不同的主要函数

| CL | typelisp |
|---|---|
| `string-upcase` / `string-downcase` | `upcase` / `downcase` |
| `read`（从流读取） | `read-sexpr` |
| `pathname` | `to-pathname` |
| `floor` 等的双参数版本 | `floor-div` `ceiling-div` `round-div` `truncate-div` |
| `mapcar` | `map`（参数顺序相反。第 4 节） |
| `length`（向量） | `len` |
| `hash-table-count` | `count` / `size` |

函数一览见[内置函数](../reference/functions/README.md)。

## 12. 其他没有的东西

- `progv`、`symbol-function`、`symbol-value`
- `*readtable*` 与 `copy-readtable`、`readtable-case`（读取宏本身可以用 `set-macro-character` 定义）
- 逻辑路径名、通配符路径名
- `input-stream-p` / `output-stream-p`（流的方向由类型决定）
