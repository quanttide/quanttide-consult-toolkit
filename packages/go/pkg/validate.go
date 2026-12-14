package quanttide_consult

import (
	"regexp"
	"strings"
)

// ValidationError 领域校验失败：原因文案与校验规则一一对应。
type ValidationError struct {
	Message string
}

func (e *ValidationError) Error() string { return e.Message }

// uuidPattern 匹配 UUID 形状：8-4-4-4-12 位十六进制。
var uuidPattern = regexp.MustCompile(`^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`)

func isUUID(value string) bool { return uuidPattern.MatchString(value) }

// Validate 检查必填字段、id 格式与子方案命名前缀。
func (s Solution) Validate() error {
	if err := s.validate(); err != nil {
		return err
	}
	return nil
}

// ValidateForCreate 校验新建输入：ID 可为空（由存储端生成），非空时必须为 UUID，
// 其余字段与 Validate 同一套规则。
func (s Solution) ValidateForCreate() error {
	if err := s.validateForCreate(); err != nil {
		return err
	}
	return nil
}

func (s Solution) validate() *ValidationError {
	if s.ID == "" {
		return &ValidationError{Message: "id is required"}
	}
	if !isUUID(s.ID) {
		return &ValidationError{Message: "id must be a UUID"}
	}
	return s.validateFields()
}

func (s Solution) validateForCreate() *ValidationError {
	if s.ID != "" && !isUUID(s.ID) {
		return &ValidationError{Message: "id must be a UUID"}
	}
	return s.validateFields()
}

func (s Solution) validateFields() *ValidationError {
	if s.Name == "" {
		return &ValidationError{Message: "name is required"}
	}
	if s.Title == "" {
		return &ValidationError{Message: "title is required"}
	}
	if s.Content == "" {
		return &ValidationError{Message: "content is required"}
	}
	if s.Parent != "" && !strings.HasPrefix(s.Name, s.Parent+"-") {
		return &ValidationError{Message: `name must start with parent + "-"`}
	}
	return nil
}
