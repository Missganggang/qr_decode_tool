

# 二维码解析工具

一个简单易用的二维码解析工具，支持通过上传、拖拽或粘贴图片的方式快速解析二维码内容。

## 功能特点

- 多方式导入图片：支持选择本地图片文件、拖拽图片到页面、粘贴剪贴板中的图片（如QQ/微信截图）
- 实时预览：上传的图片会显示预览
- 快速解析：自动识别图片中的二维码并提取内容
- 一键复制：解析结果可直接复制到剪贴板
- 简洁界面：轻量、无广告的用户界面

## 安装与运行

### 前提条件

需要安装 [Rust](https://www.rust-lang.org/learn/get-started) 开发环境（包含Cargo包管理器）

### 步骤

1. 克隆仓库

```bash
git clone <仓库地址>
cd qr_decode_tool
```

1. 运行项目

```bash
cargo run
```

1. 访问工具
   打开浏览器，访问 `http://127.0.0.1:8787` 即可使用

## 使用方法

1. **导入图片**：

- - 点击"选择图片"按钮，从本地选择包含二维码的图片
  - 将图片直接拖拽到页面中间的虚线区域
  - 复制图片（如QQ/微信截图）后，在虚线区域按 `Ctrl+V` 粘贴

1. **查看结果**：

- - 图片上传后会自动解析，解析结果会显示在下方文本框中
  - 若存在多个二维码，结果会用空行分隔

1. **其他操作**：

- - 点击"一键复制"可将解析结果复制到剪贴板
  - 点击"清空"可重置页面，清除当前内容

## 技术栈

- **前端**：HTML5、CSS3、原生JavaScript
- **后端**：Rust
- **Web框架**：axum（Rust）
- **二维码解析**：rqrr（Rust二维码解析库）
- **图片处理**：image（Rust图片处理库）

## 项目结构

```plain
qr_decode_tool/
├── static/               # 前端静态资源
│   └── index.html        # 主页面
├── src/
│   └── main.rs           # 后端核心代码
├── Cargo.toml            # Rust依赖配置
└── .gitignore            # Git忽略文件配置
```

## 注意事项

- 为提高解析成功率，建议确保图片中的二维码清晰、完整，尽量避免模糊、倾斜或被遮挡
- 支持常见图片格式：PNG、JPEG、GIF、WebP、BMP、TIFF等
- 解析速度取决于图片大小和二维码复杂度，通常毫秒级完成

## 许可证







---





# **标准部署方案**：

Rust 服务跑在本机 `127.0.0.1:8787`，对外只开放 Nginx（80/443），Nginx 反代到 Rust，并且可选让 Nginx 直接托管静态页面。

> 以 Debian/Ubuntu 为例

------

## Nginx 全部反代到 Rust（页面 + /api 都走 Rust）

### 1）服务器准备

```bash
sudo apt update
sudo apt install -y nginx git curl
```

安装 Rust（如果服务器上要编译）：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 2）上传/放置项目

推荐放到：

```bash
sudo mkdir -p /opt/qr_decode_tool
sudo chown -R $USER:$USER /opt/qr_decode_tool
```

把你本地项目拷进去（或在服务器 git clone），保证结构是：

```
/opt/qr_decode_tool
  Cargo.toml
  src/main.rs
  static/index.html
```





### 3）编译并运行（先测试）

```bash
cd /opt/qr_decode_tool
cargo build --release
./target/release/qr_decode_tool
```





##### 注意这里：

你编译的过程中如果出现下面这个报错说明：服务器上没有 C 编译/链接工具链，Rust 编译一些依赖（比如 proc-macro2 的 build script）时需要系统的 cc（一般是 gcc/clang）。所以编译失败，当然也就不会生成 ./target/release/qr_decode_tool

~~~bash
error: could not compile proc-macro2 (build script) due to 1 previous error
~~~

解决方法（按你是 Debian/Ubuntu 的环境，直接装构建工具就行。）

1）安装 cc / gcc（必装）

~~~bash
apt update
apt install -y build-essential pkg-config
~~~

`build-essential` 里包含 `gcc/g++/make`，会提供 `cc`

`pkg-config` 以后一些库也常用到

安装完验证：

```bash
cc --version
gcc --version
```

重新编译（建议先 clean）

~~~bash
cd /opt/qr_decode_tool
cargo clean
cargo build --release
~~~

成功后再运行：

```bash
./target/release/qr_decode_tool
```





此时访问 `http://127.0.0.1:8787` 在服务器本机能打开就 OK。

> 建议保持监听 `127.0.0.1:8787`（只给 Nginx 用，更安全）。

### 4）做成 systemd 常驻服务

创建服务文件：

```bash
sudo tee /etc/systemd/system/qr-decode.service >/dev/null <<'EOF'
[Unit]
Description=QR Decode Tool (Rust)
After=network.target

[Service]
Type=simple
WorkingDirectory=/opt/qr_decode_tool
ExecStart=/opt/qr_decode_tool/target/release/qr_decode_tool
Restart=on-failure
RestartSec=2
User=www-data
Group=www-data

# 可选：限制资源，防滥用
NoNewPrivileges=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
EOF
```

给权限（确保 www-data 能读 static 目录）：

```bash
sudo chown -R www-data:www-data /opt/qr_decode_tool
```

启动并设开机自启：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now qr-decode
sudo systemctl status qr-decode --no-pager
```

### 5）配置 Nginx 反代

创建站点配置：

```bash
sudo tee /etc/nginx/sites-available/qr-decode >/dev/null <<'EOF'
server {
    listen 80;
    server_name your.domain.com;  # 改成你的域名或服务器IP

    # 上传截图可能比较大，调大点
    client_max_body_size 20m;

    location / {
        proxy_pass http://127.0.0.1:8787;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
EOF
```

启用站点并重载：

```bash
sudo ln -s /etc/nginx/sites-available/qr-decode /etc/nginx/sites-enabled/qr-decode
sudo nginx -t
sudo systemctl reload nginx
```

现在访问：`http://your.domain.com` 就会到你的工具页面。

------

## 

## 上 HTTPS（可选但建议）

如果你有域名已解析到服务器：

```bash
sudo apt install -y certbot python3-certbot-nginx
sudo certbot --nginx -d your.domain.com
```

证书自动续期一般会自动配置好。

------



