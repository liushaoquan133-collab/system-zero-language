函数的2阶段：
-------

1. 求值 Lambda：构造闭包

`λx. body`在当前环境 `ρ` 中求值，得到:

&#32; `Closure(x, body, ρ)`

函数体此时**还没有执行**。闭包记住的是它定义时可见的环境，也就是词法作用域所需的信息。

### 2. 求值 Apply：调用闭包

对：

`function(argument)`

求值时：

1\. 求出函数表达式，得到闭包；

2\. 求出实参；

3\. 从闭包捕获的环境出发，加入 `x ↦ argument_value`；

4\. 在这个新环境中求值闭包的 body。

`call_env = closure.env + { closure.param ↦ argument_value }`
