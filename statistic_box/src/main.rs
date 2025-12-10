use std::fs::File;
use std::io::Write;
use reqwest::blocking::Client;

/** cargo watch -x "run" */
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    download_font();

    println!("End!");
    Ok(())
}

fn download_font() {
		println!("download_font!");
	  const FONT_URL: &str = "https://raw.githubusercontent.com/thugcrowd/gangshit/master/gangshit2.flf";
		// 创建请求客户端实例并请求
	  let client = Client::new();
	  let response = client
	      .get(FONT_URL)
	      .send()
	      .expect("Failed to download FIGlet font");
		// 创建文件实例并保存
	  let mut file = File::create("gangshit1.flf").expect("Failed to create font file");
	  // 隐形引入(std::io::Write)
	  file.write_all(&response.bytes().expect("Failed to read font bytes"))
	        .expect("Failed to write to font file");
}
