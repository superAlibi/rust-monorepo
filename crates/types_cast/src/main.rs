// 抑制因溢出导致的类型转换错误。
#![allow(overflowing_literals)]

fn main() {
    let decimal = 65.4321_f32;

    // 错误！不支持隐式转换
    // let integer: u8 = decimal;
    // FIXME ^ 注释掉这一行

    // 显式转换
    let integer = decimal as u8;
    let character = integer as char;

    // 错误！转换规则存在限制。
    // 浮点数不能直接转换为 char。
    // let character = decimal as char;
    // FIXME ^ 注释掉这一行

    println!("Casting: {} -> {} -> {}", decimal, integer, character);

    // 将任意值转换为无符号类型 T 时，
    // 会反复加上或减去 T::MAX + 1，直到值能放入新类型——
    // 但仅当像上面那样指定了 #![allow(overflowing_literals)] 时才会如此。
    // 否则编译器会报错。

    // 1000 已经能放入 u16
    println!("1000 as a u16 is: {}", 1000 as u16);

    // 1000 - 256 - 256 - 256 = 232
    // 底层实现会保留最低的 8 位（LSB），
    // 其余位向最高位（MSB）方向被截断。
    println!("1000 as a u8 is : {}", 1000 as u8);
    // -1 + 256 = 255
    println!("  -1 as a u8 is : {}", (-1i8) as u8);

    // 对于正数，这与取模运算相同
    println!("1000 mod 256 is : {}", 1000 % 256);

    // 转换为有符号类型时，（按位）结果与
    // 先转换为对应的无符号类型相同。若该值的
    // 最高位为 1，则结果为负数。

    // 当然，若值本身已经能放入目标类型则另当别论。
    println!(" 128 as a i16 is: {}", 128 as i16);

    // 边界情况：128 在 8 位二进制补码中表示为 -128
    println!(" 128 as a i8 is : {}", 128 as i8);

    // 重复上面的示例
    // 1000 as u8 -> 232
    println!("1000 as a u8 is : {}", 1000 as u8);
    // 232 在 8 位二进制补码中表示为 -24
    println!(" 232 as a i8 is : {}", 232 as i8);

    // 自 Rust 1.45 起，`as` 在浮点数转整数时会执行*饱和转换*。
    // 若浮点值超过上界或低于下界，返回值等于被越过的那个边界。

    // 300.0 as u8 为 255
    println!(" 300.0 as u8 is : {}", 300.0_f32 as u8);
    // -100.0 as u8 为 0
    println!("-100.0 as u8 is : {}", -100.0_f32 as u8);
    // nan as u8 为 0
    println!("   nan as u8 is : {}", f32::NAN as u8);

    // 此行为会带来少量运行时开销，可通过 unsafe 方法避免，
    // 但结果可能溢出并返回**不可靠的值**。请谨慎使用：
    unsafe {
        // 300.0 as u8 为 44
        println!(" 300.0 as u8 is : {}", 300.0_f32.to_int_unchecked::<u8>());
        // -100.0 as u8 为 156
        println!(
            "-100.0 as u8 is : {}",
            (-100.0_f32).to_int_unchecked::<u8>()
        );
        // nan as u8 为 0
        println!("   nan as u8 is : {}", f32::NAN.to_int_unchecked::<u8>());
    }
}
