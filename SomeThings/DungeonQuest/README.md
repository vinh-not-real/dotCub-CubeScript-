# CUBE QUEST - HÀNH TRÌNH TRONG HANG ĐỘNG MA QUỶ

## 📖 Giới thiệu game

**Cube Quest** là một tựa game nhập vai văn bản (text adventure RPG) được viết bằng ngôn ngữ **CubeScript (.cub)** của **dotCub**. Game kéo dài khoảng **5-6 phút** chơi bình thường, không speedrun.

### 🎮 Cơ chế gameplay:
- **Trò chuyện & Lựa chọn**: Tương tác với NPC và đưa ra quyết định
- **Chiến đấu hệ thống turn-based**: Tấn công, phòng thủ, hồi máu
- **Quản lý tài nguyên**: Vàng, bình máu, trang bị
- **Hệ thống cấp độ (leveling)**: Lên cấp tăng stats
- **Câu đố & Puzzles**: Giải đố để tiến bộ
- **Boss battle cuối cùng**: Trận chiến épics

## 📚 Cấu trúc game

```
SomeThings/DungeonQuest/
├── game_files/
│   ├── dungeon.cub          # File game chính (~1000 dòng)
│   └── diceroll.cube        # Extension hỗ trợ roll dice
└── README.md                # Hướng dẫn này
```

## 🕹️ Cách chơi

### Khởi động game:

```bash
cargo run -- SomeThings/DungeonQuest/game_files/dungeon.cub
```

Hoặc nếu đã build tool `dotcub`:

```bash
dotcub SomeThings/DungeonQuest/game_files/dungeon.cub
```

### Các bước cơ bản:

1. **Tạo nhân vật**: Chọn tên và lớp (Chiến Binh/Pháp Sư/Đạo Chích)
2. **Khám phá 6 Floor**: Mỗi floor có câu chuyện riêng
3. **Chiến đấu**: Đối đầu với quái vật theo lượt
4. **Giải đố**: Tìm câu trả lời đúng để mở đường
5. **Thu thập trang bị**: Gươm, khiên, vật tổ cổ xưa
6. **Đối mặt Boss**: Dragongate ở floor cuối

## 🏆 Hệ thống combat

Mỗi lượt combat bạn có thể:

| Hành động | Mô tả |
|-----------|-------|
| **A (Attack)** | Tấn công - damage = attack + roll_dice(6) - enemy_def |
| **B (Defend)** | Phòng thủ - giảm 50% sát thương nhận vào |
| **H (Heal)** | Uống bình máu (+30 HP) - tốn 1 potion |

### Critical hit:
- Roll 20-sided dice
- Nếu ≥ 18 → Critical! Damage gấp đôi!

## 📊 Classes ban đầu

| Lớp | HP | ATK | DEF | Mô tả |
|-----|----|-----|-----|-------|
| **Chiến Binh** | 120 | 15 | 8 | Mạnh mẽ, bền bỉ |
| **Pháp Sư** | 90 | 18 | 3 | Sát thương cao, ít giáp |
| **Đạo Chích** | 100 | 14 | 5 | Cân bằng giữa offense/defense |

## 🗺️ Lộ trình game

```
Floor 1: Khung Rừng U Tối
├─ Encounter: Con Rac
└─ Puzzle: Bản đồ/Sách

Floor 2: Cầu Cổ Điển
└─ Trickster già: Câu đố nến

Floor 3: Hang Tinh Thể
├─ Option L: Goblin fight
├─ Option R: Ran Độc
└─ Option G: Golem Đá (nhận Gray Dane sword)

Floor 4: Cổng Lâu Đài
├─ Dragon Tuan
└─ Nhận Shield Ma Thuật

Floor 5: Thử Thách
├─ Bàn thờ ma thuật
└─ Ghost Merchant

Floor 6: TRÁI TIM BLACKCASTLE
└─ BOSS: DRAGON GATE (HP: 100, ATK: 20)
```

## 💰 Tính điểm cuối game

```
Score = Vàng + (Level × 50) + EXP thu thập
```

### Danh hiệu:
- **≥ 300 điểm**: HERO OF FORGOTTEN REALM ⭐⭐⭐
- **≥ 150 điểm**: WARRIOR OF LIGHT ⭐⭐
- **< 150 điểm**: SURVIVOR ⭐

## 🔧 Kỹ thuật

### Ngôn ngữ CubeScript
Game sử dụng các cú pháp:
- Biến: `var hp = 100`
- Hàm: `func combat(name, hp, atk)`
- Vòng lặp: `while hp > 0 do ... end`
- Input: `input("Prompt: ", var_name)`
- Extension system: `getExtention("diceroll")`

### Extensions
- **diceroll.cube**: Hỗ trợ rolling random numbers

## 🛠️ Build & Development

```bash
# Clone repository
git clone https://github.com/user/dotcub.git
cd dotcub

# Build project
cargo build --release

# Run game
cargo run --release -- SomeThings/DungeonQuest/game_files/dungeon.cub
```

## 📝 Ghi chú

- Game được thiết kế cho playtime trung bình **5-6 phút**
- Có thể replay nhiều lần với các class khác nhau
- Mỗi lựa chọn ảnh hưởng đến phần thưởng và final score
- Có "bad ending" nếu HP xuống 0

## 🎉 Kết thúc

Chơi game là hành trình khám phá! Mỗi quyết định đều quan trọng. Chúc bạn thành công trong việc tìm Trái Tim Dragongate!

---

**Made with ❤️ using CubeScript (.cub) on dotCub interpreter**
