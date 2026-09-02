/**
 * 查找本目录下的 front_of_house.rs 文件. 文件中的声明层级就是本模块的层级.
 */
mod front_of_house;

use front_of_house::hosting;

pub mod customer {
    pub fn eat_at_restaurant() {
        super::hosting::add_to_waitlist();
    }
}