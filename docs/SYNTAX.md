# LOQ Syntax Guide (Draft)

## Variables

```loq
let answer = 42;
const language = "LOQ";
```

## Functions

```loq
fn add(a, b) {
    return a + b;
}
```

## Conditions and loops

```loq
if (answer >= 42) {
    print("ready");
} else {
    print("not ready");
}

while (answer > 0) {
    answer -= 1;
}
```

These examples describe the intended syntax. Parser and runtime support are not
implemented in the initial lexer milestone.
