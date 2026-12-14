package quanttide_consult

import "fmt"

// RepositoryError 仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 ApplicationError。
// 封口是公共 API 的稳定契约：第三方错误必须转换为三种标准错误之一。
type RepositoryError interface {
	error
	repositoryError()
}

// RepositoryNotFoundError 表示目标不存在；Get 不用它（用 (nil, nil)），Delete 与 Update 用它。
type RepositoryNotFoundError struct {
	ID string
}

func (e *RepositoryNotFoundError) Error() string { return "没有方案：" + e.ID }

func (*RepositoryNotFoundError) repositoryError() {}

// RepositoryRejectedError 表示仓储端拒绝了一次已通过本地校验的操作；
// Status 是可选的底层诊断信息而非业务语义，0 表示未提供。
type RepositoryRejectedError struct {
	Status  int
	Message string
}

func (e *RepositoryRejectedError) Error() string {
	if e.Status != 0 {
		return fmt.Sprintf("服务端回了 %d：%s", e.Status, e.Message)
	}
	return "服务端拒绝：" + e.Message
}

func (*RepositoryRejectedError) repositoryError() {}

// RepositoryUnavailableError 表示连不上仓储端或响应读不了。
type RepositoryUnavailableError struct {
	Message string
}

func (e *RepositoryUnavailableError) Error() string { return "连不上服务端：" + e.Message }

func (*RepositoryUnavailableError) repositoryError() {}

// ApplicationError Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验。
type ApplicationError interface {
	error
	applicationError()
}

// NotFoundError 表示定位不到方案，Target 是 id 或 name。
type NotFoundError struct {
	Target string
}

func (e *NotFoundError) Error() string { return "没有方案：" + e.Target }

func (*NotFoundError) applicationError() {}

// AmbiguousError 只在按 name 定位撞上多条时产生，Count 是命中条数。
type AmbiguousError struct {
	Name  string
	Count int
}

func (e *AmbiguousError) Error() string {
	return fmt.Sprintf("name「%s」对上 %d 条方案，改用 id", e.Name, e.Count)
}

func (*AmbiguousError) applicationError() {}

// RepositoryFailure 包装仓储拒绝与不可用错误。
type RepositoryFailure struct {
	Err RepositoryError
}

func (e *RepositoryFailure) Error() string {
	if e.Err == nil {
		return ""
	}
	return e.Err.Error()
}

func (e *RepositoryFailure) Unwrap() error {
	if e.Err == nil {
		return nil
	}
	return e.Err
}

func (*RepositoryFailure) applicationError() {}

// ValidationFailure 表示进仓储前的领域校验失败。
type ValidationFailure struct {
	Err *ValidationError
}

func (e *ValidationFailure) Error() string {
	if e.Err == nil {
		return "方案不合规"
	}
	return "方案不合规：" + e.Err.Error()
}

func (e *ValidationFailure) Unwrap() error {
	if e.Err == nil {
		return nil
	}
	return e.Err
}

func (*ValidationFailure) applicationError() {}

// ConvertRepositoryError 把 RepositoryError 单向转换为 ApplicationError。
// err 为 nil 回 nil；RepositoryNotFoundError 直转成 NotFoundError，其余包进 RepositoryFailure。
func ConvertRepositoryError(err RepositoryError) ApplicationError {
	if err == nil {
		return nil
	}
	if notFound, ok := err.(*RepositoryNotFoundError); ok {
		if notFound == nil {
			return nil
		}
		return &NotFoundError{Target: notFound.ID}
	}
	return &RepositoryFailure{Err: err}
}
