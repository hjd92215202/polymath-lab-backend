-- 1. 清理旧表（注意：这会删除现有测试数据）
DROP TABLE IF EXISTS media_assets CASCADE;
DROP TABLE IF EXISTS error_analysis CASCADE;
DROP TABLE IF EXISTS experiment_logs CASCADE;
DROP TABLE IF EXISTS research_nodes CASCADE;
DROP TABLE IF EXISTS domains CASCADE;

-- 2. 创建核心研究节点表
-- 将之前的 domain_id (INT) 修改为 domain_name (VARCHAR)，直接匹配 Rust 代码
CREATE TABLE research_nodes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    domain_name VARCHAR(50) NOT NULL,       -- 对应代码中的 payload.domain_name
    title VARCHAR(255) NOT NULL,
    
    -- 名校级思维模型字段
    pain_point TEXT,                        -- 对应痛点
    first_principles TEXT,                 -- 对应第一性原理
    gold_insight TEXT,                     -- 提炼出的金句
    
    -- 灵活扩展字段 (JSONB 是核心，用于存储不同领域的特有参数)
    domain_data JSONB DEFAULT '{}', 
    
    status VARCHAR(20) DEFAULT 'learning',  -- learning, mastered, archived
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- 3. 创建实验记录表 (Experiment Logs)
CREATE TABLE experiment_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id UUID REFERENCES research_nodes(id) ON DELETE CASCADE,
    hypothesis TEXT NOT NULL,               -- 实验假设
    action_taken TEXT NOT NULL,            -- 执行动作
    observation TEXT,                      -- 观测结论
    conclusion TEXT,                       -- 最终结论
    is_success BOOLEAN,                    -- 是否验证成功
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- 4. 创建误差分析表 (Error Analysis)
CREATE TABLE error_analysis (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id UUID REFERENCES research_nodes(id) ON DELETE CASCADE,
    error_type VARCHAR(50),                -- 错误分桶
    evidence TEXT,                         -- 证据
    fix_plan TEXT,                         -- 修复动作
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- 5. 媒体素材表 (Media Assets)
CREATE TABLE media_assets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id UUID REFERENCES research_nodes(id) ON DELETE CASCADE,
    file_type VARCHAR(20),          -- image, audio, video, code
    file_url TEXT NOT NULL,
    description TEXT
);